//! {{description}}

mod editor;

use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use std::sync::Arc;

/// Lowest and highest gain the parameter allows, in decibels.
const GAIN_RANGE_DB: f32 = 30.0;

pub struct {{crate_name | pascal_case}} {
    params: Arc<{{crate_name | pascal_case}}Params>,
}

#[derive(Params)]
pub struct {{crate_name | pascal_case}}Params {
    /// Editor size, saved with the plugin state.
    #[persist = "editor-state"]
    editor_state: Arc<EguiState>,

    /// Stored as a linear factor, shown in dB.
    #[id = "gain"]
    pub gain: FloatParam,
}

impl Default for {{crate_name | pascal_case}} {
    fn default() -> Self {
        Self { params: Arc::new({{crate_name | pascal_case}}Params::default()) }
    }
}

impl Default for {{crate_name | pascal_case}}Params {
    fn default() -> Self {
        Self {
            editor_state: editor::default_state(),
            gain: FloatParam::new(
                "Gain",
                util::db_to_gain(0.0),
                FloatRange::Skewed {
                    min: util::db_to_gain(-GAIN_RANGE_DB),
                    max: util::db_to_gain(GAIN_RANGE_DB),
                    factor: FloatRange::gain_skew_factor(-GAIN_RANGE_DB, GAIN_RANGE_DB),
                },
            )
            // Smoothing avoids clicks when the value jumps.
            .with_smoother(SmoothingStyle::Logarithmic(50.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_gain_to_db(2))
            .with_string_to_value(formatters::s2v_f32_gain_to_db()),
        }
    }
}

impl Plugin for {{crate_name | pascal_case}} {
    const NAME: &'static str = "{{project-name}}";
    const VENDOR: &'static str = "tiefkuehllachs";
    const URL: &'static str = "https://github.com/tiefkuehllachs/{{project-name}}";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create(self.params.clone())
    }

    /// Runs on the audio thread: no allocation, no locking, no printing in here.
    /// Prepare buffers in `initialize` and share state with the editor through atomics.
    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        for channel_samples in buffer.iter_samples() {
            let gain = self.params.gain.smoothed.next();
            for sample in channel_samples {
                *sample *= gain;
            }
        }
        ProcessStatus::Normal
    }
}

impl ClapPlugin for {{crate_name | pascal_case}} {
    const CLAP_ID: &'static str = "io.github.tiefkuehllachs.{{project-name}}";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("{{description}}");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] =
        &[ClapFeature::AudioEffect, ClapFeature::Stereo, ClapFeature::Mono, ClapFeature::Utility];
}

impl Vst3Plugin for {{crate_name | pascal_case}} {
    /// Derived from the project name when the project was created. Keep it once the plugin
    /// is in use: hosts find saved instances by this id.
    const VST3_CLASS_ID: [u8; 16] = *b"{{vst3_id}}";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Tools];
}

nih_export_clap!({{crate_name | pascal_case}});
nih_export_vst3!({{crate_name | pascal_case}});

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-3, "{a} is not close to {b}");
    }

    #[test]
    fn gain_starts_at_unity() {
        let params = {{crate_name | pascal_case}}Params::default();
        assert_close(params.gain.default_plain_value(), 1.0);
    }

    #[test]
    fn gain_range_ends_at_plus_minus_30_db() {
        let params = {{crate_name | pascal_case}}Params::default();
        assert_close(util::gain_to_db(params.gain.preview_plain(0.0)), -GAIN_RANGE_DB);
        assert_close(util::gain_to_db(params.gain.preview_plain(1.0)), GAIN_RANGE_DB);
    }
}
