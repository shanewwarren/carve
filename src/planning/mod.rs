// Chunk planning algorithm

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
}
