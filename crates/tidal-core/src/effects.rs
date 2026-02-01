//! TidalCycles effect parameter database
//!
//! Contains definitions of all SuperDirt effect parameters with their
//! types, ranges, and documentation.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// An effect parameter value range
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectRange {
    /// Minimum value
    pub min: f64,
    /// Maximum value
    pub max: f64,
    /// Default value
    pub default: f64,
}

/// A TidalCycles effect parameter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effect {
    /// Parameter name
    pub name: String,
    /// Parameter type (typically Double or Int)
    pub param_type: String,
    /// Short description
    pub description: String,
    /// Value range (if applicable)
    pub range: Option<EffectRange>,
    /// Example usage
    pub examples: Vec<String>,
    /// Category (e.g., "volume", "filter", "spatial", "sample")
    pub category: String,
}

/// Database of TidalCycles effects
#[derive(Debug, Clone, Default)]
pub struct EffectDatabase {
    effects: HashMap<String, Effect>,
}

impl EffectDatabase {
    /// Create a new empty effect database
    pub fn new() -> Self {
        Self {
            effects: HashMap::new(),
        }
    }

    /// Load the built-in effect database
    pub fn builtin() -> Self {
        let mut db = Self::new();
        db.load_builtin_effects();
        db
    }

    /// Get an effect by name
    pub fn get(&self, name: &str) -> Option<&Effect> {
        self.effects.get(name)
    }

    /// Get all effects
    pub fn all(&self) -> impl Iterator<Item = &Effect> {
        self.effects.values()
    }

    /// Get effects matching a prefix
    pub fn with_prefix(&self, prefix: &str) -> Vec<&Effect> {
        self.effects
            .values()
            .filter(|e| e.name.starts_with(prefix))
            .collect()
    }

    /// Get effects by category
    pub fn by_category(&self, category: &str) -> Vec<&Effect> {
        self.effects
            .values()
            .filter(|e| e.category == category)
            .collect()
    }

    fn load_builtin_effects(&mut self) {
        // Volume/Amplitude
        self.add_effect(Effect {
            name: "gain".into(),
            param_type: "Pattern Double".into(),
            description: "Adjust volume level".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 2.0,
                default: 1.0,
            }),
            examples: vec![
                r#"d1 $ sound "bd" # gain 0.8"#.into(),
                r#"d1 $ sound "bd*4" # gain "1 0.5 0.8 0.6""#.into(),
            ],
            category: "volume".into(),
        });

        self.add_effect(Effect {
            name: "amp".into(),
            param_type: "Pattern Double".into(),
            description: "Amplitude multiplier".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.4,
            }),
            examples: vec![r#"d1 $ sound "bd" # amp 0.5"#.into()],
            category: "volume".into(),
        });

        // Spatial
        self.add_effect(Effect {
            name: "pan".into(),
            param_type: "Pattern Double".into(),
            description: "Stereo panning (0=left, 0.5=center, 1=right)".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.5,
            }),
            examples: vec![
                r#"d1 $ sound "bd sd" # pan "0 1""#.into(),
                r#"d1 $ sound "bd*4" # pan rand"#.into(),
            ],
            category: "spatial".into(),
        });

        self.add_effect(Effect {
            name: "orbit".into(),
            param_type: "Pattern Int".into(),
            description: "Send to specific effect bus".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 11.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # orbit 1"#.into()],
            category: "spatial".into(),
        });

        // Filter
        self.add_effect(Effect {
            name: "lpf".into(),
            param_type: "Pattern Double".into(),
            description: "Low-pass filter cutoff frequency (Hz)".into(),
            range: Some(EffectRange {
                min: 20.0,
                max: 20000.0,
                default: 20000.0,
            }),
            examples: vec![
                r#"d1 $ sound "bd" # lpf 1000"#.into(),
                r#"d1 $ sound "bd*4" # lpf (range 200 4000 sine)"#.into(),
            ],
            category: "filter".into(),
        });

        self.add_effect(Effect {
            name: "hpf".into(),
            param_type: "Pattern Double".into(),
            description: "High-pass filter cutoff frequency (Hz)".into(),
            range: Some(EffectRange {
                min: 20.0,
                max: 20000.0,
                default: 20.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # hpf 500"#.into()],
            category: "filter".into(),
        });

        self.add_effect(Effect {
            name: "bpf".into(),
            param_type: "Pattern Double".into(),
            description: "Band-pass filter center frequency (Hz)".into(),
            range: Some(EffectRange {
                min: 20.0,
                max: 20000.0,
                default: 440.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # bpf 1000"#.into()],
            category: "filter".into(),
        });

        self.add_effect(Effect {
            name: "lpq".into(),
            param_type: "Pattern Double".into(),
            description: "Low-pass filter resonance".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # lpf 1000 # lpq 0.3"#.into()],
            category: "filter".into(),
        });

        self.add_effect(Effect {
            name: "hpq".into(),
            param_type: "Pattern Double".into(),
            description: "High-pass filter resonance".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # hpf 500 # hpq 0.2"#.into()],
            category: "filter".into(),
        });

        self.add_effect(Effect {
            name: "bpq".into(),
            param_type: "Pattern Double".into(),
            description: "Band-pass filter resonance".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # bpf 1000 # bpq 0.5"#.into()],
            category: "filter".into(),
        });

        self.add_effect(Effect {
            name: "vowel".into(),
            param_type: "Pattern String".into(),
            description: "Formant filter (a, e, i, o, u)".into(),
            range: None,
            examples: vec![
                r#"d1 $ sound "bd*4" # vowel "a e i o""#.into(),
                r#"d1 $ sound "bass" # vowel "<a e i o u>""#.into(),
            ],
            category: "filter".into(),
        });

        // Pitch
        self.add_effect(Effect {
            name: "speed".into(),
            param_type: "Pattern Double".into(),
            description: "Playback speed (affects pitch)".into(),
            range: Some(EffectRange {
                min: -10.0,
                max: 10.0,
                default: 1.0,
            }),
            examples: vec![
                r#"d1 $ sound "bd" # speed 2"#.into(),
                r#"d1 $ sound "bd" # speed "-1""#.into(),
            ],
            category: "pitch".into(),
        });

        self.add_effect(Effect {
            name: "note".into(),
            param_type: "Pattern Note".into(),
            description: "Set pitch by note/semitone".into(),
            range: Some(EffectRange {
                min: -128.0,
                max: 128.0,
                default: 0.0,
            }),
            examples: vec![
                r#"d1 $ sound "superpiano" # note "0 4 7""#.into(),
                r#"d1 $ sound "superpiano" # note "c e g""#.into(),
            ],
            category: "pitch".into(),
        });

        self.add_effect(Effect {
            name: "accelerate".into(),
            param_type: "Pattern Double".into(),
            description: "Pitch slide during playback".into(),
            range: Some(EffectRange {
                min: -10.0,
                max: 10.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # accelerate 2"#.into()],
            category: "pitch".into(),
        });

        // Sample playback
        self.add_effect(Effect {
            name: "begin".into(),
            param_type: "Pattern Double".into(),
            description: "Sample start position (0-1)".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # begin 0.5"#.into()],
            category: "sample".into(),
        });

        self.add_effect(Effect {
            name: "end".into(),
            param_type: "Pattern Double".into(),
            description: "Sample end position (0-1)".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 1.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # end 0.5"#.into()],
            category: "sample".into(),
        });

        self.add_effect(Effect {
            name: "loop".into(),
            param_type: "Pattern Int".into(),
            description: "Number of sample loops".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 16.0,
                default: 1.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # loop 2"#.into()],
            category: "sample".into(),
        });

        self.add_effect(Effect {
            name: "cut".into(),
            param_type: "Pattern Int".into(),
            description: "Cut group (samples in same group cut each other)".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 16.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd*4" # cut 1"#.into()],
            category: "sample".into(),
        });

        self.add_effect(Effect {
            name: "legato".into(),
            param_type: "Pattern Double".into(),
            description: "Sample length multiplier".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 10.0,
                default: 1.0,
            }),
            examples: vec![r#"d1 $ sound "bd*4" # legato 0.5"#.into()],
            category: "sample".into(),
        });

        self.add_effect(Effect {
            name: "sustain".into(),
            param_type: "Pattern Double".into(),
            description: "Sustain time in seconds".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 10.0,
                default: 1.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # sustain 0.1"#.into()],
            category: "sample".into(),
        });

        // Effects/FX
        self.add_effect(Effect {
            name: "delay".into(),
            param_type: "Pattern Double".into(),
            description: "Delay wet/dry mix".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # delay 0.5"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "delaytime".into(),
            param_type: "Pattern Double".into(),
            description: "Delay time in cycles".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.5,
            }),
            examples: vec![r#"d1 $ sound "bd" # delay 0.5 # delaytime 0.25"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "delayfeedback".into(),
            param_type: "Pattern Double".into(),
            description: "Delay feedback amount".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.5,
            }),
            examples: vec![r#"d1 $ sound "bd" # delay 0.5 # delayfeedback 0.8"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "room".into(),
            param_type: "Pattern Double".into(),
            description: "Reverb room size".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # room 0.5"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "size".into(),
            param_type: "Pattern Double".into(),
            description: "Reverb size".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.5,
            }),
            examples: vec![r#"d1 $ sound "bd" # room 0.5 # size 0.8"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "dry".into(),
            param_type: "Pattern Double".into(),
            description: "Dry signal level".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 1.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # dry 0.5"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "crush".into(),
            param_type: "Pattern Double".into(),
            description: "Bit crushing (lower = more crushed)".into(),
            range: Some(EffectRange {
                min: 1.0,
                max: 16.0,
                default: 16.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # crush 4"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "coarse".into(),
            param_type: "Pattern Int".into(),
            description: "Sample rate reduction".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 32.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # coarse 8"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "distort".into(),
            param_type: "Pattern Double".into(),
            description: "Distortion amount".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # distort 0.5"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "shape".into(),
            param_type: "Pattern Double".into(),
            description: "Waveshaping distortion".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # shape 0.5"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "tremolo".into(),
            param_type: "Pattern Double".into(),
            description: "Tremolo depth".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # tremolo 0.5"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "tremolorate".into(),
            param_type: "Pattern Double".into(),
            description: "Tremolo rate".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 20.0,
                default: 1.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # tremolo 0.5 # tremolorate 4"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "phaser".into(),
            param_type: "Pattern Double".into(),
            description: "Phaser depth".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # phaser 0.5"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "phaserrate".into(),
            param_type: "Pattern Double".into(),
            description: "Phaser rate".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 20.0,
                default: 1.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # phaser 0.5 # phaserrate 2"#.into()],
            category: "fx".into(),
        });

        // Envelope
        self.add_effect(Effect {
            name: "attack".into(),
            param_type: "Pattern Double".into(),
            description: "Attack time in seconds".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 2.0,
                default: 0.001,
            }),
            examples: vec![r#"d1 $ sound "bd" # attack 0.1"#.into()],
            category: "envelope".into(),
        });

        self.add_effect(Effect {
            name: "hold".into(),
            param_type: "Pattern Double".into(),
            description: "Hold time in seconds".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 2.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "bd" # hold 0.2"#.into()],
            category: "envelope".into(),
        });

        self.add_effect(Effect {
            name: "release".into(),
            param_type: "Pattern Double".into(),
            description: "Release time in seconds".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 2.0,
                default: 0.2,
            }),
            examples: vec![r#"d1 $ sound "bd" # release 0.5"#.into()],
            category: "envelope".into(),
        });

        // DJ-style effects
        self.add_effect(Effect {
            name: "djf".into(),
            param_type: "Pattern Double".into(),
            description: "DJ-style filter (0=lpf, 0.5=off, 1=hpf)".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.5,
            }),
            examples: vec![
                r#"d1 $ sound "bd*4" # djf 0.2"#.into(),
                r#"d1 $ sound "bd*4" # djf (slow 4 sine)"#.into(),
            ],
            category: "filter".into(),
        });

        // Leslie effect
        self.add_effect(Effect {
            name: "leslie".into(),
            param_type: "Pattern Double".into(),
            description: "Leslie speaker effect".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }),
            examples: vec![r#"d1 $ sound "superpiano" # leslie 1"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "lrate".into(),
            param_type: "Pattern Double".into(),
            description: "Leslie rotation rate".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 20.0,
                default: 1.0,
            }),
            examples: vec![r#"d1 $ sound "superpiano" # leslie 1 # lrate 2"#.into()],
            category: "fx".into(),
        });

        self.add_effect(Effect {
            name: "lsize".into(),
            param_type: "Pattern Double".into(),
            description: "Leslie size".into(),
            range: Some(EffectRange {
                min: 0.0,
                max: 1.0,
                default: 0.1,
            }),
            examples: vec![r#"d1 $ sound "superpiano" # leslie 1 # lsize 0.5"#.into()],
            category: "fx".into(),
        });
    }

    fn add_effect(&mut self, effect: Effect) {
        self.effects.insert(effect.name.clone(), effect);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_database() {
        let db = EffectDatabase::builtin();
        assert!(db.get("gain").is_some());
        assert!(db.get("pan").is_some());
        assert!(db.get("lpf").is_some());
    }

    #[test]
    fn test_prefix_search() {
        let db = EffectDatabase::builtin();
        let results = db.with_prefix("delay");
        assert!(results.len() >= 3); // delay, delaytime, delayfeedback
    }

    #[test]
    fn test_by_category() {
        let db = EffectDatabase::builtin();
        let filters = db.by_category("filter");
        assert!(filters.iter().any(|e| e.name == "lpf"));
        assert!(filters.iter().any(|e| e.name == "hpf"));
    }
}
