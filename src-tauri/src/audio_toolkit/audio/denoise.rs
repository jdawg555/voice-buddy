use nnnoiseless::DenoiseState;

pub const DENOISE_SAMPLE_RATE: u32 = 48_000;
pub const FRAME_SIZE: usize = DenoiseState::FRAME_SIZE;

pub struct Denoiser {
    state: Box<DenoiseState<'static>>,
    in_buf: Vec<f32>,
    scratch_in: Vec<f32>,
    scratch_out: Vec<f32>,
}

impl Denoiser {
    pub fn new() -> Self {
        Self {
            state: DenoiseState::new(),
            in_buf: Vec::with_capacity(FRAME_SIZE * 4),
            scratch_in: vec![0.0; FRAME_SIZE],
            scratch_out: vec![0.0; FRAME_SIZE],
        }
    }

    pub fn reset(&mut self) {
        self.in_buf.clear();
        self.state = DenoiseState::new();
    }

    /// Push raw 48kHz mono f32 samples (any chunk size), emit denoised
    /// samples into `out` once enough have buffered for a 480-sample
    /// frame. Samples are passed through nnnoiseless which expects
    /// i16-scaled floats internally; we scale up on entry and back on
    /// exit so callers see the same -1..1 range they sent in.
    pub fn push(&mut self, samples: &[f32], out: &mut Vec<f32>) {
        self.in_buf.extend_from_slice(samples);

        while self.in_buf.len() >= FRAME_SIZE {
            for (dst, src) in self
                .scratch_in
                .iter_mut()
                .zip(self.in_buf.iter().take(FRAME_SIZE))
            {
                *dst = src * 32768.0;
            }
            let _vad = self
                .state
                .process_frame(&mut self.scratch_out, &self.scratch_in);
            for sample in &self.scratch_out {
                out.push(sample / 32768.0);
            }
            self.in_buf.drain(..FRAME_SIZE);
        }
    }
}

impl Default for Denoiser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_size_matches_nnnoiseless() {
        assert_eq!(FRAME_SIZE, 480);
    }

    #[test]
    fn empty_input_emits_nothing() {
        let mut d = Denoiser::new();
        let mut out = Vec::new();
        d.push(&[], &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn partial_frame_buffers_no_output() {
        let mut d = Denoiser::new();
        let mut out = Vec::new();
        let samples = vec![0.0_f32; 200];
        d.push(&samples, &mut out);
        assert!(
            out.is_empty(),
            "should buffer until a full frame is available"
        );
    }

    #[test]
    fn full_frame_produces_one_frame_out() {
        let mut d = Denoiser::new();
        let mut out = Vec::new();
        let samples = vec![0.0_f32; FRAME_SIZE];
        d.push(&samples, &mut out);
        assert_eq!(out.len(), FRAME_SIZE);
    }

    #[test]
    fn multiple_chunks_emit_correct_total() {
        let mut d = Denoiser::new();
        let mut out = Vec::new();
        for _ in 0..3 {
            d.push(&vec![0.0_f32; FRAME_SIZE], &mut out);
        }
        assert_eq!(out.len(), FRAME_SIZE * 3);
    }

    #[test]
    fn unaligned_chunks_still_emit_aligned_frames() {
        let mut d = Denoiser::new();
        let mut out = Vec::new();
        d.push(&vec![0.0_f32; 700], &mut out);
        assert_eq!(out.len(), FRAME_SIZE);
        d.push(&vec![0.0_f32; 300], &mut out);
        assert_eq!(out.len(), FRAME_SIZE * 2);
    }

    #[test]
    fn reset_clears_internal_buffer() {
        let mut d = Denoiser::new();
        let mut out = Vec::new();
        d.push(&vec![0.0_f32; 200], &mut out);
        d.reset();
        d.push(&vec![0.0_f32; 280], &mut out);
        assert!(
            out.is_empty(),
            "after reset the prior partial frame must be discarded"
        );
    }
}
