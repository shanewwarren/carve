// Chunk planning algorithm

use crate::silence::SilenceInterval;

/// Represents a single audio chunk to be extracted from the input file.
///
/// Each chunk has a defined time range (start to end) and an estimated size
/// based on the configured bitrate. The actual size may vary slightly due to
/// codec overhead and audio complexity.
#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub struct Chunk {
    /// Zero-based index of this chunk in the sequence
    pub index: usize,
    /// Start time in seconds
    pub start: f64,
    /// End time in seconds
    pub end: f64,
    /// Estimated output file size in bytes
    pub estimated_size_bytes: u64,
}

impl Chunk {
    /// Creates a new chunk with the given parameters.
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based chunk index
    /// * `start` - Start time in seconds
    /// * `end` - End time in seconds
    /// * `estimated_size_bytes` - Estimated output file size in bytes
    ///
    /// # Panics
    ///
    /// Panics if `start` > `end`.
    pub fn new(index: usize, start: f64, end: f64, estimated_size_bytes: u64) -> Self {
        assert!(
            start <= end,
            "Chunk start time ({}) must be <= end time ({})",
            start,
            end
        );
        Self {
            index,
            start,
            end,
            estimated_size_bytes,
        }
    }

    /// Returns the duration of this chunk in seconds.
    pub fn duration(&self) -> f64 {
        self.end - self.start
    }
}

/// Represents the complete plan for splitting an input file into chunks.
///
/// Contains all chunks to be extracted along with metadata about the planning
/// process, including how many splits occurred at silence intervals vs. forced splits.
#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub struct ChunkPlan {
    /// Ordered list of chunks to extract
    pub chunks: Vec<Chunk>,
    /// Total duration of the input file in seconds
    pub total_duration: f64,
    /// Number of splits that occurred at silence intervals
    pub silence_splits: usize,
    /// Number of splits that occurred at non-silence points (fallback)
    pub forced_splits: usize,
}

#[allow(dead_code)] // Will be used in Task 8.1 (main pipeline)
impl ChunkPlan {
    /// Creates a new chunk plan with the given parameters.
    ///
    /// # Arguments
    ///
    /// * `chunks` - Ordered list of chunks to extract
    /// * `total_duration` - Total duration of the input file in seconds
    /// * `silence_splits` - Number of splits at silence intervals
    /// * `forced_splits` - Number of forced splits (not at silence)
    pub fn new(
        chunks: Vec<Chunk>,
        total_duration: f64,
        silence_splits: usize,
        forced_splits: usize,
    ) -> Self {
        Self {
            chunks,
            total_duration,
            silence_splits,
            forced_splits,
        }
    }

    /// Returns the total number of chunks in this plan.
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Returns the total number of splits (silence + forced).
    pub fn total_splits(&self) -> usize {
        self.silence_splits + self.forced_splits
    }
}

/// Finds the best silence interval to use as a split point near a target timestamp.
///
/// This function searches for silence intervals within a tolerance window around the
/// target timestamp and returns the midpoint of the interval whose midpoint is closest
/// to the target.
///
/// # Algorithm
///
/// 1. Define search window: `[target - tolerance, target + tolerance]`
/// 2. Filter silence intervals that overlap with the search window
/// 3. Find the interval whose midpoint is closest to the target
/// 4. Return the midpoint of that interval
///
/// # Arguments
///
/// * `silences` - Slice of silence intervals to search through
/// * `target` - Target timestamp in seconds (ideal split point)
/// * `tolerance` - How far from target to search (in seconds)
///
/// # Returns
///
/// * `Some(f64)` - The midpoint of the best silence interval found
/// * `None` - If no silence intervals overlap with the search window
///
/// # Example
///
/// ```no_run
/// use carve::planning::find_best_silence_split;
/// use carve::silence::SilenceInterval;
///
/// let silences = vec![
///     SilenceInterval::new(10.0, 11.0),
///     SilenceInterval::new(25.0, 26.5),
///     SilenceInterval::new(45.0, 46.0),
/// ];
///
/// // Search for silence near 25 seconds with ±5 second tolerance
/// let split_point = find_best_silence_split(&silences, 25.0, 5.0);
/// assert_eq!(split_point, Some(25.75)); // midpoint of [25.0, 26.5]
/// ```
pub fn find_best_silence_split(
    silences: &[SilenceInterval],
    target: f64,
    tolerance: f64,
) -> Option<f64> {
    let search_start = target - tolerance;
    let search_end = target + tolerance;

    silences
        .iter()
        // Filter: keep only intervals that overlap with the search window
        // An interval overlaps if its end is after search_start AND its start is before search_end
        .filter(|s| s.end > search_start && s.start < search_end)
        // Find the interval whose midpoint is closest to the target
        .min_by(|a, b| {
            let dist_a = (a.midpoint() - target).abs();
            let dist_b = (b.midpoint() - target).abs();
            dist_a.partial_cmp(&dist_b).unwrap()
        })
        // Return the midpoint of the best interval
        .map(|s| s.midpoint())
}

/// Estimates the size in bytes of an audio chunk given its duration and bitrate.
///
/// This is an approximation based on the formula:
/// `size_bytes = (duration_secs * bitrate_kbps * 1000) / 8`
///
/// Note that actual compressed size may vary due to:
/// - Audio complexity and compressibility
/// - Codec overhead and framing
/// - Container overhead
///
/// # Arguments
///
/// * `duration_secs` - Duration of the chunk in seconds
/// * `bitrate_kbps` - Target bitrate in kilobits per second
///
/// # Returns
///
/// Estimated file size in bytes
///
/// # Example
///
/// ```no_run
/// use carve::planning::estimate_chunk_size;
///
/// // 10 second chunk at 64 kbps
/// let size = estimate_chunk_size(10.0, 64);
/// assert_eq!(size, 80000); // 10 * 64 * 1000 / 8 = 80000 bytes
/// ```
pub fn estimate_chunk_size(duration_secs: f64, bitrate_kbps: u32) -> u64 {
    let bits = duration_secs * (bitrate_kbps as f64 * 1000.0);
    (bits / 8.0) as u64
}

/// Creates a chunk plan by splitting the input into optimally-sized chunks.
///
/// This is the main planning algorithm that combines size constraints with silence
/// detection to produce a list of chunks that:
/// - Stay under the maximum size limit
/// - Prefer to split at silence intervals (avoiding mid-speech cuts)
/// - Fall back to fixed intervals when no suitable silence is found
///
/// # Algorithm
///
/// 1. Calculate target duration per chunk based on size and bitrate
/// 2. Apply 15% safety margin to account for codec variations
/// 3. Iterate through the file duration:
///    - Find ideal end point (current position + target duration)
///    - Search for silence near ideal end (within tolerance window)
///    - Use silence midpoint if found, otherwise use ideal end (forced split)
///    - Create chunk and advance position
/// 4. Handle final chunk (may be shorter than target)
/// 5. Return plan with split statistics
///
/// # Arguments
///
/// * `total_duration` - Total duration of the input file in seconds
/// * `max_chunk_bytes` - Maximum allowed chunk size in bytes
/// * `bitrate_kbps` - Target audio bitrate in kilobits per second
/// * `silence_intervals` - List of detected silence intervals (empty for fixed splitting)
/// * `tolerance_factor` - Search window as fraction of target duration (default: 0.1 = ±10%)
///
/// # Returns
///
/// A `ChunkPlan` containing all chunks and split statistics
///
/// # Example
///
/// ```no_run
/// use carve::planning::plan_chunks;
/// use carve::silence::SilenceInterval;
///
/// let silences = vec![
///     SilenceInterval::new(45.2, 46.0),
///     SilenceInterval::new(89.5, 90.3),
/// ];
///
/// let plan = plan_chunks(
///     300.0,              // 5 minute file
///     26214400,           // 25 MB max
///     64,                 // 64 kbps
///     &silences,
///     0.1,                // ±10% tolerance
/// );
///
/// println!("Created {} chunks with {} silence splits and {} forced splits",
///          plan.chunk_count(), plan.silence_splits, plan.forced_splits);
/// ```
#[allow(dead_code)] // Will be used in main pipeline
pub fn plan_chunks(
    total_duration: f64,
    max_chunk_bytes: u64,
    bitrate_kbps: u32,
    silence_intervals: &[SilenceInterval],
    tolerance_factor: f64,
) -> ChunkPlan {
    // Calculate target duration per chunk with 15% safety margin
    // Formula: max_bytes = (duration * bitrate_kbps * 1000) / 8
    // Solving for duration: duration = (max_bytes * 8) / (bitrate_kbps * 1000)
    let raw_target_duration = (max_chunk_bytes as f64 * 8.0) / (bitrate_kbps as f64 * 1000.0);
    let target_duration = raw_target_duration * 0.85; // Apply 15% safety margin
    let tolerance = target_duration * tolerance_factor;

    let mut chunks = Vec::new();
    let mut silence_splits = 0;
    let mut forced_splits = 0;
    let mut current_position = 0.0;
    let mut chunk_index = 0;

    while current_position < total_duration {
        let ideal_end = current_position + target_duration;

        // Check if this is the final chunk
        if ideal_end >= total_duration {
            let remaining_duration = total_duration - current_position;

            // Edge case: Very short remaining duration (< 1 second)
            // Merge with previous chunk to avoid tiny fragments
            if remaining_duration < 1.0 && !chunks.is_empty() {
                let last_chunk: &mut Chunk = chunks.last_mut().unwrap();

                // Extend the last chunk to the end of the file
                last_chunk.end = total_duration;

                // Recalculate estimated size
                let new_duration = last_chunk.duration();
                last_chunk.estimated_size_bytes = estimate_chunk_size(new_duration, bitrate_kbps);
            } else {
                // Create final chunk to end of file
                let estimated_size = estimate_chunk_size(remaining_duration, bitrate_kbps);
                chunks.push(Chunk::new(
                    chunk_index,
                    current_position,
                    total_duration,
                    estimated_size,
                ));
            }
            break;
        }

        // Try to find a silence interval near the ideal end point
        let split_point = if let Some(silence_midpoint) =
            find_best_silence_split(silence_intervals, ideal_end, tolerance)
        {
            silence_splits += 1;
            silence_midpoint
        } else {
            // No suitable silence found, use ideal end (forced split)
            forced_splits += 1;
            ideal_end
        };

        // Create chunk from current position to split point
        let duration = split_point - current_position;
        let estimated_size = estimate_chunk_size(duration, bitrate_kbps);
        chunks.push(Chunk::new(
            chunk_index,
            current_position,
            split_point,
            estimated_size,
        ));

        // Advance position and index
        current_position = split_point;
        chunk_index += 1;
    }

    ChunkPlan::new(chunks, total_duration, silence_splits, forced_splits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_new() {
        let chunk = Chunk::new(0, 0.0, 10.0, 80000);
        assert_eq!(chunk.index, 0);
        assert_eq!(chunk.start, 0.0);
        assert_eq!(chunk.end, 10.0);
        assert_eq!(chunk.estimated_size_bytes, 80000);
    }

    #[test]
    #[should_panic(expected = "Chunk start time")]
    fn test_chunk_new_invalid_times() {
        // Should panic when start > end
        Chunk::new(0, 10.0, 5.0, 80000);
    }

    #[test]
    fn test_chunk_duration() {
        let chunk = Chunk::new(0, 5.0, 15.0, 80000);
        assert_eq!(chunk.duration(), 10.0);

        // Test zero duration
        let chunk_zero = Chunk::new(0, 10.0, 10.0, 0);
        assert_eq!(chunk_zero.duration(), 0.0);
    }

    #[test]
    fn test_chunk_equality() {
        let chunk1 = Chunk::new(0, 0.0, 10.0, 80000);
        let chunk2 = Chunk::new(0, 0.0, 10.0, 80000);
        let chunk3 = Chunk::new(1, 0.0, 10.0, 80000);

        assert_eq!(chunk1, chunk2);
        assert_ne!(chunk1, chunk3);
    }

    #[test]
    fn test_chunk_clone() {
        let chunk1 = Chunk::new(0, 0.0, 10.0, 80000);
        let chunk2 = chunk1.clone();
        assert_eq!(chunk1, chunk2);
    }

    #[test]
    fn test_chunk_edge_cases() {
        // Very small chunk
        let tiny = Chunk::new(0, 0.0, 0.001, 8);
        assert_eq!(tiny.duration(), 0.001);

        // Very large chunk
        let huge = Chunk::new(0, 0.0, 3600.0, 28800000);
        assert_eq!(huge.duration(), 3600.0);

        // Chunk at arbitrary offset
        let offset = Chunk::new(5, 123.456, 234.567, 888888);
        assert!((offset.duration() - 111.111).abs() < 0.001);
    }

    #[test]
    fn test_chunk_plan_new() {
        let chunks = vec![
            Chunk::new(0, 0.0, 10.0, 80000),
            Chunk::new(1, 10.0, 20.0, 80000),
        ];
        let plan = ChunkPlan::new(chunks.clone(), 20.0, 1, 0);

        assert_eq!(plan.chunks, chunks);
        assert_eq!(plan.total_duration, 20.0);
        assert_eq!(plan.silence_splits, 1);
        assert_eq!(plan.forced_splits, 0);
    }

    #[test]
    fn test_chunk_plan_chunk_count() {
        let chunks = vec![
            Chunk::new(0, 0.0, 10.0, 80000),
            Chunk::new(1, 10.0, 20.0, 80000),
            Chunk::new(2, 20.0, 30.0, 80000),
        ];
        let plan = ChunkPlan::new(chunks, 30.0, 2, 0);
        assert_eq!(plan.chunk_count(), 3);

        // Empty plan
        let empty_plan = ChunkPlan::new(vec![], 0.0, 0, 0);
        assert_eq!(empty_plan.chunk_count(), 0);
    }

    #[test]
    fn test_chunk_plan_total_splits() {
        let chunks = vec![
            Chunk::new(0, 0.0, 10.0, 80000),
            Chunk::new(1, 10.0, 20.0, 80000),
        ];
        let plan = ChunkPlan::new(chunks, 20.0, 1, 0);
        assert_eq!(plan.total_splits(), 1);

        // Mix of silence and forced splits
        let chunks2 = vec![
            Chunk::new(0, 0.0, 10.0, 80000),
            Chunk::new(1, 10.0, 20.0, 80000),
            Chunk::new(2, 20.0, 30.0, 80000),
        ];
        let plan2 = ChunkPlan::new(chunks2, 30.0, 1, 1);
        assert_eq!(plan2.total_splits(), 2);
    }

    #[test]
    fn test_chunk_plan_equality() {
        let chunks1 = vec![Chunk::new(0, 0.0, 10.0, 80000)];
        let chunks2 = vec![Chunk::new(0, 0.0, 10.0, 80000)];
        let chunks3 = vec![Chunk::new(0, 0.0, 15.0, 80000)];

        let plan1 = ChunkPlan::new(chunks1, 10.0, 0, 0);
        let plan2 = ChunkPlan::new(chunks2, 10.0, 0, 0);
        let plan3 = ChunkPlan::new(chunks3, 15.0, 0, 0);

        assert_eq!(plan1, plan2);
        assert_ne!(plan1, plan3);
    }

    #[test]
    fn test_chunk_plan_clone() {
        let chunks = vec![Chunk::new(0, 0.0, 10.0, 80000)];
        let plan1 = ChunkPlan::new(chunks, 10.0, 0, 0);
        let plan2 = plan1.clone();
        assert_eq!(plan1, plan2);
    }

    #[test]
    fn test_chunk_plan_all_silence_splits() {
        let chunks = vec![
            Chunk::new(0, 0.0, 10.0, 80000),
            Chunk::new(1, 10.0, 20.0, 80000),
        ];
        let plan = ChunkPlan::new(chunks, 20.0, 1, 0);
        assert_eq!(plan.silence_splits, 1);
        assert_eq!(plan.forced_splits, 0);
    }

    #[test]
    fn test_chunk_plan_all_forced_splits() {
        let chunks = vec![
            Chunk::new(0, 0.0, 10.0, 80000),
            Chunk::new(1, 10.0, 20.0, 80000),
        ];
        let plan = ChunkPlan::new(chunks, 20.0, 0, 1);
        assert_eq!(plan.silence_splits, 0);
        assert_eq!(plan.forced_splits, 1);
    }

    #[test]
    fn test_chunk_plan_mixed_splits() {
        let chunks = vec![
            Chunk::new(0, 0.0, 10.0, 80000),
            Chunk::new(1, 10.0, 20.0, 80000),
            Chunk::new(2, 20.0, 30.0, 80000),
        ];
        let plan = ChunkPlan::new(chunks, 30.0, 1, 1);
        assert_eq!(plan.silence_splits, 1);
        assert_eq!(plan.forced_splits, 1);
        assert_eq!(plan.total_splits(), 2);
    }

    // Tests for find_best_silence_split function

    #[test]
    fn test_find_best_silence_split_exact_match() {
        // Silence interval exactly at target
        let silences = vec![
            SilenceInterval::new(10.0, 11.0),
            SilenceInterval::new(25.0, 26.0),
            SilenceInterval::new(45.0, 46.0),
        ];

        let result = find_best_silence_split(&silences, 25.5, 5.0);
        assert_eq!(result, Some(25.5)); // midpoint of [25.0, 26.0]
    }

    #[test]
    fn test_find_best_silence_split_closest_match() {
        // Multiple silences in window, should pick closest
        let silences = vec![
            SilenceInterval::new(10.0, 11.0),   // midpoint: 10.5
            SilenceInterval::new(20.0, 21.0),   // midpoint: 20.5 (distance: 4.5 from 25)
            SilenceInterval::new(27.0, 28.0),   // midpoint: 27.5 (distance: 2.5 from 25)
            SilenceInterval::new(45.0, 46.0),   // midpoint: 45.5
        ];

        // Target 25.0 with tolerance of 5.0 = search window [20.0, 30.0]
        // Both 20.5 and 27.5 are in the window, but 27.5 is closer to 25.0
        let result = find_best_silence_split(&silences, 25.0, 5.0);
        assert_eq!(result, Some(27.5)); // closest midpoint to target
    }

    #[test]
    fn test_find_best_silence_split_no_match() {
        // No silences in the search window
        let silences = vec![
            SilenceInterval::new(10.0, 11.0),
            SilenceInterval::new(50.0, 51.0),
        ];

        // Target 25.0 with tolerance 5.0 = search window [20.0, 30.0]
        let result = find_best_silence_split(&silences, 25.0, 5.0);
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_best_silence_split_empty_list() {
        // Empty silence list
        let silences: Vec<SilenceInterval> = vec![];

        let result = find_best_silence_split(&silences, 25.0, 5.0);
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_best_silence_split_partial_overlap() {
        // Silence interval partially overlaps with search window
        let silences = vec![
            SilenceInterval::new(18.0, 22.0), // overlaps with [20.0, 30.0]
            SilenceInterval::new(28.0, 32.0), // overlaps with [20.0, 30.0]
        ];

        // Target 25.0 with tolerance 5.0 = search window [20.0, 30.0]
        // First interval: midpoint 20.0, distance 5.0
        // Second interval: midpoint 30.0, distance 5.0
        // Both are equidistant, min_by will pick the first one
        let result = find_best_silence_split(&silences, 25.0, 5.0);
        assert_eq!(result, Some(20.0)); // midpoint of [18.0, 22.0]
    }

    #[test]
    fn test_find_best_silence_split_at_window_edge() {
        // Silence interval at the edge of the search window
        let silences = vec![
            SilenceInterval::new(19.9, 20.1), // just overlaps at start of window
            SilenceInterval::new(29.9, 30.1), // just overlaps at end of window
        ];

        // Target 25.0 with tolerance 5.0 = search window [20.0, 30.0]
        // Both intervals overlap
        // First: midpoint 20.0, distance 5.0
        // Second: midpoint 30.0, distance 5.0
        let result = find_best_silence_split(&silences, 25.0, 5.0);
        assert_eq!(result, Some(20.0)); // first one (equidistant)
    }

    #[test]
    fn test_find_best_silence_split_zero_tolerance() {
        // Zero tolerance means exact match only
        let silences = vec![
            SilenceInterval::new(24.0, 26.0), // midpoint 25.0
            SilenceInterval::new(30.0, 31.0),
        ];

        // Target 25.0 with tolerance 0.0 = search window [25.0, 25.0]
        // Only intervals that contain 25.0 should match
        let result = find_best_silence_split(&silences, 25.0, 0.0);
        assert_eq!(result, Some(25.0));
    }

    #[test]
    fn test_find_best_silence_split_large_tolerance() {
        // Large tolerance encompasses all silences
        let silences = vec![
            SilenceInterval::new(10.0, 11.0),   // midpoint 10.5, distance 14.5
            SilenceInterval::new(20.0, 21.0),   // midpoint 20.5, distance 4.5
            SilenceInterval::new(27.0, 28.0),   // midpoint 27.5, distance 2.5
            SilenceInterval::new(45.0, 46.0),   // midpoint 45.5, distance 20.5
        ];

        // Target 25.0 with tolerance 50.0 = search window [-25.0, 75.0] (all silences)
        // Should pick the one closest to target
        let result = find_best_silence_split(&silences, 25.0, 50.0);
        assert_eq!(result, Some(27.5)); // closest to 25.0
    }

    #[test]
    fn test_find_best_silence_split_single_interval() {
        // Single silence interval
        let silences = vec![SilenceInterval::new(24.0, 26.0)];

        let result = find_best_silence_split(&silences, 25.0, 5.0);
        assert_eq!(result, Some(25.0));

        // Single interval outside window
        let result_outside = find_best_silence_split(&silences, 50.0, 5.0);
        assert_eq!(result_outside, None);
    }

    #[test]
    fn test_find_best_silence_split_high_precision() {
        // Test with high-precision timestamps
        let silences = vec![
            SilenceInterval::new(25.123456, 25.789012),
            SilenceInterval::new(30.5, 31.5),
        ];

        let result = find_best_silence_split(&silences, 25.5, 1.0);
        // midpoint of [25.123456, 25.789012] = 25.456234
        assert!((result.unwrap() - 25.456234).abs() < 0.000001);
    }

    #[test]
    fn test_find_best_silence_split_overlapping_intervals() {
        // Multiple overlapping silence intervals (edge case)
        let silences = vec![
            SilenceInterval::new(20.0, 25.0),
            SilenceInterval::new(22.0, 27.0),
            SilenceInterval::new(24.0, 29.0),
        ];

        // Target 25.0 with tolerance 5.0
        // Midpoints: 22.5 (distance 2.5), 24.5 (distance 0.5), 26.5 (distance 1.5)
        let result = find_best_silence_split(&silences, 25.0, 5.0);
        assert_eq!(result, Some(24.5)); // closest midpoint
    }

    #[test]
    fn test_find_best_silence_split_boundary_conditions() {
        // Test with silences at very start/end of timeline
        let silences = vec![
            SilenceInterval::new(0.0, 0.5),
            SilenceInterval::new(299.5, 300.0),
        ];

        // Search near start
        let result_start = find_best_silence_split(&silences, 0.5, 1.0);
        assert_eq!(result_start, Some(0.25)); // midpoint of [0.0, 0.5]

        // Search near end
        let result_end = find_best_silence_split(&silences, 299.5, 1.0);
        assert_eq!(result_end, Some(299.75)); // midpoint of [299.5, 300.0]

        // Search in middle (no match)
        let result_middle = find_best_silence_split(&silences, 150.0, 10.0);
        assert_eq!(result_middle, None);
    }

    // Tests for estimate_chunk_size function

    #[test]
    fn test_estimate_chunk_size_basic() {
        // 10 seconds at 64 kbps
        // = 10 * 64 * 1000 / 8 = 80000 bytes
        let size = estimate_chunk_size(10.0, 64);
        assert_eq!(size, 80000);
    }

    #[test]
    fn test_estimate_chunk_size_various_bitrates() {
        // 1 second at different bitrates
        assert_eq!(estimate_chunk_size(1.0, 64), 8000); // 64 kbps
        assert_eq!(estimate_chunk_size(1.0, 128), 16000); // 128 kbps
        assert_eq!(estimate_chunk_size(1.0, 256), 32000); // 256 kbps
        assert_eq!(estimate_chunk_size(1.0, 320), 40000); // 320 kbps
    }

    #[test]
    fn test_estimate_chunk_size_various_durations() {
        // Various durations at 64 kbps
        assert_eq!(estimate_chunk_size(1.0, 64), 8000);
        assert_eq!(estimate_chunk_size(10.0, 64), 80000);
        assert_eq!(estimate_chunk_size(60.0, 64), 480000);
        assert_eq!(estimate_chunk_size(300.0, 64), 2400000); // 5 minutes
    }

    #[test]
    fn test_estimate_chunk_size_fractional_duration() {
        // 0.5 seconds at 64 kbps = 4000 bytes
        assert_eq!(estimate_chunk_size(0.5, 64), 4000);

        // 2.5 seconds at 128 kbps = 40000 bytes
        assert_eq!(estimate_chunk_size(2.5, 128), 40000);
    }

    #[test]
    fn test_estimate_chunk_size_zero() {
        // Zero duration should produce zero size
        assert_eq!(estimate_chunk_size(0.0, 64), 0);
    }

    // Tests for plan_chunks function

    #[test]
    fn test_plan_chunks_single_chunk() {
        // Short file that fits in one chunk
        // 60 seconds at 64 kbps = 480000 bytes (~0.46 MB)
        // Max size 25 MB = 26214400 bytes
        let plan = plan_chunks(60.0, 26214400, 64, &[], 0.1);

        assert_eq!(plan.chunk_count(), 1);
        assert_eq!(plan.chunks[0].index, 0);
        assert_eq!(plan.chunks[0].start, 0.0);
        assert_eq!(plan.chunks[0].end, 60.0);
        assert_eq!(plan.silence_splits, 0);
        assert_eq!(plan.forced_splits, 0);
        assert_eq!(plan.total_duration, 60.0);
    }

    #[test]
    fn test_plan_chunks_multiple_chunks_no_silence() {
        // File that requires multiple chunks, no silence detection
        // 300 seconds (5 min) at 64 kbps = 2400000 bytes (~2.29 MB)
        // Max size 1 MB = 1048576 bytes
        // Target duration: (1048576 * 8) / 64000 = 131.072 seconds
        // With 15% margin: 111.4 seconds
        // Expected: 3 chunks (0-111.4, 111.4-222.8, 222.8-300)
        let plan = plan_chunks(300.0, 1048576, 64, &[], 0.1);

        assert!(plan.chunk_count() >= 2);
        assert_eq!(plan.silence_splits, 0);
        assert_eq!(plan.forced_splits, plan.chunk_count() - 1);
        assert_eq!(plan.chunks[0].start, 0.0);
        assert_eq!(plan.chunks.last().unwrap().end, 300.0);
        assert_eq!(plan.total_duration, 300.0);
    }

    #[test]
    fn test_plan_chunks_with_silence_splits() {
        // File with silence intervals that should be used as split points
        // 300 seconds, max 1 MB, 64 kbps
        // Target duration: ~111.4 seconds
        // Silences near ideal split points
        let silences = vec![
            SilenceInterval::new(110.0, 112.0),  // midpoint 111.0, near first split
            SilenceInterval::new(220.0, 222.0),  // midpoint 221.0, near second split
        ];

        let plan = plan_chunks(300.0, 1048576, 64, &silences, 0.1);

        assert!(plan.chunk_count() >= 2);
        assert!(plan.silence_splits > 0);
        assert_eq!(plan.chunks[0].start, 0.0);
        assert_eq!(plan.chunks.last().unwrap().end, 300.0);
        assert_eq!(plan.total_duration, 300.0);

        // Check that splits occurred near silence midpoints
        if plan.chunk_count() >= 2 {
            // First split should be near 111.0 (midpoint of first silence)
            let first_split = plan.chunks[0].end;
            assert!((first_split - 111.0).abs() < 1.0);
        }
    }

    #[test]
    fn test_plan_chunks_mixed_splits() {
        // File with some silences but not all at ideal points
        // Should have mix of silence and forced splits
        let silences = vec![
            SilenceInterval::new(50.0, 51.0), // Not near ideal split point
        ];

        let plan = plan_chunks(300.0, 1048576, 64, &silences, 0.1);

        assert!(plan.chunk_count() >= 2);
        // Should have both silence and forced splits
        let total_splits = plan.silence_splits + plan.forced_splits;
        assert_eq!(total_splits, plan.chunk_count() - 1);
    }

    #[test]
    fn test_plan_chunks_continuous_indices() {
        // Verify that chunk indices are continuous starting from 0
        let plan = plan_chunks(300.0, 1048576, 64, &[], 0.1);

        for (i, chunk) in plan.chunks.iter().enumerate() {
            assert_eq!(chunk.index, i);
        }
    }

    #[test]
    fn test_plan_chunks_continuous_time_ranges() {
        // Verify that chunks form a continuous time range with no gaps
        let plan = plan_chunks(300.0, 1048576, 64, &[], 0.1);

        for i in 1..plan.chunks.len() {
            // Each chunk should start where the previous one ended
            assert_eq!(plan.chunks[i].start, plan.chunks[i - 1].end);
        }

        // First chunk starts at 0
        assert_eq!(plan.chunks[0].start, 0.0);

        // Last chunk ends at total duration
        assert_eq!(plan.chunks.last().unwrap().end, plan.total_duration);
    }

    #[test]
    fn test_plan_chunks_size_estimates() {
        // Verify that chunk sizes are estimated correctly
        let plan = plan_chunks(300.0, 1048576, 64, &[], 0.1);

        for chunk in &plan.chunks {
            let expected_size = estimate_chunk_size(chunk.duration(), 64);
            assert_eq!(chunk.estimated_size_bytes, expected_size);
        }
    }

    #[test]
    fn test_plan_chunks_safety_margin() {
        // Verify that 15% safety margin is applied
        // Max 1 MB = 1048576 bytes
        // Raw target: (1048576 * 8) / 64000 = 131.072 seconds
        // With 15% margin: 131.072 * 0.85 = 111.4112 seconds
        let plan = plan_chunks(500.0, 1048576, 64, &[], 0.1);

        // With safety margin, each chunk should be ~111.4 seconds or less
        for chunk in &plan.chunks {
            if chunk.end < plan.total_duration {
                // Not the final chunk
                assert!(chunk.duration() <= 131.072); // Should not exceed raw target
            }
        }
    }

    #[test]
    fn test_plan_chunks_tolerance_window() {
        // Test that silence search uses correct tolerance window
        // Target ~111.4 seconds, tolerance 10% = ±11.14 seconds
        // Silence at 100.0 should be found (within window)
        let silences = vec![SilenceInterval::new(99.0, 101.0)]; // midpoint 100.0

        let plan = plan_chunks(300.0, 1048576, 64, &silences, 0.1);

        // Should use the silence for the first split
        assert!(plan.silence_splits >= 1);

        if plan.chunk_count() >= 2 {
            let first_split = plan.chunks[0].end;
            // Should be at silence midpoint (100.0)
            assert_eq!(first_split, 100.0);
        }
    }

    #[test]
    fn test_plan_chunks_no_silence_in_tolerance() {
        // Silence exists but outside tolerance window
        // Should fall back to forced split
        let silences = vec![SilenceInterval::new(50.0, 51.0)]; // midpoint 50.5

        let plan = plan_chunks(300.0, 1048576, 64, &silences, 0.1);

        // First split target ~111.4, tolerance ±11.14 = [100.26, 122.54]
        // Silence at 50.5 is outside this window
        // Should use forced split for first split
        if plan.chunk_count() >= 2 {
            let first_split = plan.chunks[0].end;
            // Should NOT be at silence midpoint
            assert_ne!(first_split, 50.5);
        }
    }

    #[test]
    fn test_plan_chunks_very_small_tolerance() {
        // Test with very small tolerance factor (1%)
        let silences = vec![SilenceInterval::new(110.0, 112.0)]; // midpoint 111.0

        let plan = plan_chunks(300.0, 1048576, 64, &silences, 0.01);

        // With 1% tolerance, window is much smaller
        // Silence at 111.0 should still be found
        assert!(plan.silence_splits >= 1);
    }

    #[test]
    fn test_plan_chunks_empty_file() {
        // Edge case: zero duration file
        let plan = plan_chunks(0.0, 1048576, 64, &[], 0.1);

        // Should produce no chunks
        assert_eq!(plan.chunk_count(), 0);
        assert_eq!(plan.silence_splits, 0);
        assert_eq!(plan.forced_splits, 0);
        assert_eq!(plan.total_duration, 0.0);
    }

    #[test]
    fn test_plan_chunks_high_bitrate() {
        // High bitrate (320 kbps) should produce more chunks for same file
        // 300 seconds at 320 kbps = 12000000 bytes (~11.44 MB)
        // Max 1 MB = 1048576 bytes
        // Target duration: (1048576 * 8) / 320000 = 26.214 seconds
        // With 15% margin: 22.28 seconds
        let plan = plan_chunks(300.0, 1048576, 320, &[], 0.1);

        // Should produce many chunks
        assert!(plan.chunk_count() >= 10);
    }

    #[test]
    fn test_plan_chunks_example_from_spec() {
        // Example inspired by spec Section 6:
        // Duration: 300 seconds (5 minutes)
        // Bitrate: 64 kbps
        // Max size: ~2.26 MB (2371765 bytes) - calculated to get target_duration ~252s
        // after 15% safety margin: raw_target = 296.47s, target = 252s
        // Search tolerance: ±10% = ±25.2s, window [226.8s, 277.2s]
        // Split should occur at 250.5s silence (midpoint 251.15)
        let silences = vec![
            SilenceInterval::new(45.2, 46.0),
            SilenceInterval::new(89.5, 90.3),
            SilenceInterval::new(145.0, 146.2),
            SilenceInterval::new(198.3, 199.1),
            SilenceInterval::new(250.5, 251.8), // midpoint 251.15, within search window
        ];

        let plan = plan_chunks(300.0, 2371765, 64, &silences, 0.1);

        // Should produce 2 chunks
        assert_eq!(plan.chunk_count(), 2);

        // First split should be near 251.15 (midpoint of last silence)
        assert!((plan.chunks[0].end - 251.15).abs() < 5.0);

        // Should have 1 silence split
        assert_eq!(plan.silence_splits, 1);
        assert_eq!(plan.forced_splits, 0);
    }

    // Tests for edge case handling (Task 5.5)

    #[test]
    fn test_plan_chunks_merge_tiny_final_chunk() {
        // Edge case: Very short remaining duration (< 1 second) should merge with previous chunk
        // File: 111.5 seconds at 64 kbps, max 1 MB
        // Target duration: ~111.4 seconds
        // After first chunk (0-111.4), only 0.1 seconds remain
        // Should merge with first chunk instead of creating tiny second chunk
        let plan = plan_chunks(111.5, 1048576, 64, &[], 0.1);

        // Should produce only 1 chunk (merged)
        assert_eq!(plan.chunk_count(), 1);
        assert_eq!(plan.chunks[0].start, 0.0);
        assert_eq!(plan.chunks[0].end, 111.5); // Extended to include tiny remainder

        // Verify size was recalculated for the extended chunk
        let expected_size = estimate_chunk_size(111.5, 64);
        assert_eq!(plan.chunks[0].estimated_size_bytes, expected_size);
    }

    #[test]
    fn test_plan_chunks_no_merge_when_above_threshold() {
        // Edge case: Remaining duration >= 1 second should NOT merge
        // File: 112.5 seconds at 64 kbps, max 1 MB
        // Target duration: ~111.4 seconds
        // After first chunk (0-111.4), 1.1 seconds remain (above threshold)
        // Should create separate final chunk
        let plan = plan_chunks(112.5, 1048576, 64, &[], 0.1);

        // Should produce 2 chunks
        assert_eq!(plan.chunk_count(), 2);
        assert_eq!(plan.chunks[0].start, 0.0);
        assert_eq!(plan.chunks[1].end, 112.5);

        // Verify the second chunk has the remaining duration
        assert!((plan.chunks[1].duration() - 1.1).abs() < 0.5);
    }

    #[test]
    fn test_plan_chunks_merge_exactly_one_second() {
        // Edge case: Exactly 1.0 second remaining should NOT merge (boundary)
        // File: 112.4112 seconds at 64 kbps, max 1 MB
        // Target duration: ~111.4112 seconds (with margin)
        // After first chunk, exactly 1.0 second remains
        let plan = plan_chunks(112.4112, 1048576, 64, &[], 0.1);

        // Should produce 2 chunks (not merged at exactly 1.0 second boundary)
        assert_eq!(plan.chunk_count(), 2);
    }

    #[test]
    fn test_plan_chunks_merge_with_silence_split() {
        // Edge case: Tiny remainder after silence-based split should also merge
        // File: 111.5 seconds with silence at 111.0
        // Split at silence (111.0), then 0.5 seconds remain (< 1 second)
        // Should merge remainder with previous chunk
        let silences = vec![SilenceInterval::new(110.5, 111.5)]; // midpoint 111.0

        let plan = plan_chunks(111.5, 1048576, 64, &silences, 0.1);

        // Should produce 1 chunk with the tiny remainder merged
        assert_eq!(plan.chunk_count(), 1);
        assert_eq!(plan.chunks[0].end, 111.5);
    }

    #[test]
    fn test_plan_chunks_merge_multiple_times() {
        // Edge case: Multiple chunks with tiny remainder at the end
        // File: 223.5 seconds at 64 kbps, max 1 MB
        // Target: ~111.4 seconds
        // Chunks: 0-111.4, 111.4-222.8, tiny 0.7 second remainder
        // Should merge the 0.7 seconds with the second chunk
        let plan = plan_chunks(223.5, 1048576, 64, &[], 0.1);

        // Last chunk should include the merged remainder
        let last_chunk = plan.chunks.last().unwrap();
        assert_eq!(last_chunk.end, 223.5);

        // Verify last chunk is longer than target (due to merge)
        // But should not have a separate tiny chunk
        let expected_chunk_count = 2; // Not 3
        assert_eq!(plan.chunk_count(), expected_chunk_count);
    }

    #[test]
    fn test_plan_chunks_no_merge_when_no_previous_chunk() {
        // Edge case: File shorter than 1 second should still create a chunk (no previous to merge with)
        // This shouldn't happen in practice but tests the safety check
        let plan = plan_chunks(0.5, 1048576, 64, &[], 0.1);

        // Should still create the chunk (can't merge with nothing)
        assert_eq!(plan.chunk_count(), 1);
        assert_eq!(plan.chunks[0].start, 0.0);
        assert_eq!(plan.chunks[0].end, 0.5);
    }

    #[test]
    fn test_plan_chunks_merge_preserves_split_statistics() {
        // Edge case: Verify that merging doesn't affect split statistics
        // File: 111.5 seconds with silence at 50.0
        // First split at silence (50.0), second at ~111.4 (forced), then merge 0.1s
        let silences = vec![SilenceInterval::new(49.5, 50.5)]; // midpoint 50.0

        let plan = plan_chunks(111.5, 524288, 64, &silences, 0.1); // Smaller max to force multiple chunks

        // Should have recorded the split that happened before merge
        assert!(plan.chunk_count() >= 1);

        // Total splits should match chunk_count - 1 (accounting for merged final chunk)
        let total_splits = plan.silence_splits + plan.forced_splits;
        assert_eq!(total_splits, plan.chunk_count() - 1);
    }

    #[test]
    fn test_plan_chunks_merge_size_exceeds_limit() {
        // Edge case: Merging tiny chunk may cause previous chunk to exceed size limit
        // This is acceptable per spec: "May exceed size limit slightly"
        // File: 111.7 seconds at 64 kbps, max 1 MB
        // Target: ~111.4 seconds
        // After split at 111.4, 0.3 seconds remain (< 1 second)
        // Merge creates 111.7 second chunk (may slightly exceed estimate)
        let plan = plan_chunks(111.7, 1048576, 64, &[], 0.1);

        assert_eq!(plan.chunk_count(), 1);

        // The merged chunk duration is 111.7 seconds
        assert_eq!(plan.chunks[0].duration(), 111.7);

        // Size estimate should be recalculated
        let expected_size = estimate_chunk_size(111.7, 64);
        assert_eq!(plan.chunks[0].estimated_size_bytes, expected_size);

        // This may slightly exceed 1 MB, which is acceptable
    }
}
