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
#[allow(dead_code)] // Will be used in Task 5.3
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
}
