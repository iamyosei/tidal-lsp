//! TidalCycles sample directory scanner
//!
//! Scans and indexes sample directories (dirt-samples, custom samples)
//! for use in completion and validation.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A sample entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sample {
    /// Sample name (directory name)
    pub name: String,
    /// Number of variants in the directory
    pub variants: usize,
    /// Full path to the sample directory
    pub path: PathBuf,
}

/// Database of available samples
#[derive(Debug, Clone, Default)]
pub struct SampleDatabase {
    samples: HashMap<String, Sample>,
    /// Paths that have been scanned
    scanned_paths: Vec<PathBuf>,
}

impl SampleDatabase {
    /// Create a new empty sample database
    pub fn new() -> Self {
        Self {
            samples: HashMap::new(),
            scanned_paths: Vec::new(),
        }
    }

    /// Create a database with default dirt-samples
    pub fn with_defaults() -> Self {
        let mut db = Self::new();
        db.add_default_samples();
        db
    }

    /// Get a sample by name
    pub fn get(&self, name: &str) -> Option<&Sample> {
        self.samples.get(name)
    }

    /// Get all samples
    pub fn all(&self) -> impl Iterator<Item = &Sample> {
        self.samples.values()
    }

    /// Get samples matching a prefix
    pub fn with_prefix(&self, prefix: &str) -> Vec<&Sample> {
        self.samples
            .values()
            .filter(|s| s.name.starts_with(prefix))
            .collect()
    }

    /// Check if a sample exists
    pub fn exists(&self, name: &str) -> bool {
        self.samples.contains_key(name)
    }

    /// Check if a sample variant exists
    pub fn variant_exists(&self, name: &str, variant: usize) -> bool {
        self.samples
            .get(name)
            .is_some_and(|s| variant < s.variants)
    }

    /// Scan a directory for samples
    pub fn scan_directory(&mut self, path: &Path) -> std::io::Result<usize> {
        if !path.exists() || !path.is_dir() {
            return Ok(0);
        }

        self.scanned_paths.push(path.to_path_buf());
        let mut count = 0;

        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let entry_path = entry.path();

            if entry_path.is_dir() {
                if let Some(name) = entry_path.file_name().and_then(|n| n.to_str()) {
                    // Count audio files in the directory
                    let variants = Self::count_audio_files(&entry_path);
                    if variants > 0 {
                        self.samples.insert(
                            name.to_string(),
                            Sample {
                                name: name.to_string(),
                                variants,
                                path: entry_path,
                            },
                        );
                        count += 1;
                    }
                }
            }
        }

        Ok(count)
    }

    /// Count audio files in a directory
    fn count_audio_files(path: &Path) -> usize {
        let audio_extensions = ["wav", "aif", "aiff", "flac", "ogg", "mp3"];

        std::fs::read_dir(path)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter(|e| {
                        e.path()
                            .extension()
                            .and_then(|ext| ext.to_str())
                            .is_some_and(|ext| audio_extensions.contains(&ext.to_lowercase().as_str()))
                    })
                    .count()
            })
            .unwrap_or(0)
    }

    /// Add default dirt-samples (commonly used sample names)
    fn add_default_samples(&mut self) {
        // These are the standard dirt-samples that ship with SuperDirt
        let default_samples = [
            ("808", 6),
            ("808bd", 25),
            ("808cy", 25),
            ("808hc", 5),
            ("808ht", 5),
            ("808lc", 5),
            ("808lt", 5),
            ("808mc", 5),
            ("808mt", 5),
            ("808oh", 5),
            ("808sd", 25),
            ("909", 1),
            ("ab", 12),
            ("ade", 10),
            ("ades2", 9),
            ("ades3", 7),
            ("ades4", 6),
            ("alex", 2),
            ("alphabet", 26),
            ("amencutup", 32),
            ("armora", 7),
            ("arp", 2),
            ("arpy", 11),
            ("auto", 11),
            ("baa", 7),
            ("baa2", 7),
            ("bass", 4),
            ("bass0", 3),
            ("bass1", 30),
            ("bass2", 5),
            ("bass3", 11),
            ("bassdm", 24),
            ("bassfoo", 3),
            ("battles", 2),
            ("bd", 24),
            ("bend", 4),
            ("bev", 2),
            ("bin", 2),
            ("birds", 10),
            ("birds3", 19),
            ("bleep", 13),
            ("blip", 2),
            ("blue", 2),
            ("bottle", 13),
            ("breaks125", 2),
            ("breaks152", 1),
            ("breaks157", 1),
            ("breaks165", 1),
            ("breath", 1),
            ("bubble", 8),
            ("can", 14),
            ("casio", 3),
            ("cb", 1),
            ("cc", 6),
            ("chin", 4),
            ("circus", 3),
            ("clak", 2),
            ("click", 4),
            ("clubkick", 5),
            ("co", 4),
            ("coins", 1),
            ("control", 2),
            ("cosmicg", 15),
            ("cp", 2),
            ("cr", 6),
            ("crow", 4),
            ("d", 4),
            ("db", 13),
            ("diphone", 38),
            ("diphone2", 12),
            ("dist", 16),
            ("dork2", 4),
            ("dorkbot", 2),
            ("dr", 42),
            ("dr2", 6),
            ("dr55", 4),
            ("dr_few", 8),
            ("drum", 6),
            ("drumtraks", 13),
            ("e", 8),
            ("east", 9),
            ("electro1", 13),
            ("erk", 1),
            ("f", 1),
            ("feel", 7),
            ("feelfx", 8),
            ("fest", 1),
            ("fire", 1),
            ("flick", 17),
            ("fm", 17),
            ("foo", 27),
            ("future", 17),
            ("gab", 10),
            ("gabba", 4),
            ("gabbaloud", 4),
            ("gabbalouder", 4),
            ("glasstap", 3),
            ("glitch", 8),
            ("glitch2", 8),
            ("gretsch", 24),
            ("gtr", 3),
            ("h", 7),
            ("hand", 17),
            ("hardcore", 12),
            ("hardkick", 6),
            ("haw", 6),
            ("hc", 6),
            ("hh", 13),
            ("hh27", 13),
            ("hit", 6),
            ("hmm", 1),
            ("ho", 6),
            ("hoover", 6),
            ("house", 8),
            ("ht", 16),
            ("if", 5),
            ("ifdrums", 3),
            ("incoming", 8),
            ("industrial", 32),
            ("insect", 3),
            ("invaders", 18),
            ("jazz", 8),
            ("jungbass", 20),
            ("jungle", 13),
            ("juno", 12),
            ("jvbass", 13),
            ("kicklinn", 1),
            ("koy", 2),
            ("kurt", 7),
            ("latibro", 8),
            ("led", 1),
            ("less", 4),
            ("lighter", 33),
            ("linnhats", 6),
            ("lt", 16),
            ("made", 7),
            ("made2", 1),
            ("mash", 2),
            ("mash2", 4),
            ("metal", 10),
            ("miniyeah", 4),
            ("moan", 1),
            ("monsterb", 6),
            ("moog", 7),
            ("mouth", 15),
            ("mp3", 4),
            ("msg", 9),
            ("mt", 16),
            ("mute", 28),
            ("newnotes", 15),
            ("noise", 1),
            ("noise2", 8),
            ("notes", 15),
            ("numbers", 9),
            ("oc", 4),
            ("odx", 15),
            ("off", 1),
            ("outdoor", 6),
            ("pad", 3),
            ("padlong", 1),
            ("pebbles", 1),
            ("perc", 6),
            ("peri", 15),
            ("pluck", 17),
            ("popkick", 10),
            ("print", 11),
            ("proc", 2),
            ("procshort", 8),
            ("psr", 30),
            ("rave", 8),
            ("rave2", 4),
            ("ravemono", 2),
            ("realclaps", 4),
            ("reverbkick", 1),
            ("rm", 2),
            ("rs", 1),
            ("sax", 22),
            ("sd", 2),
            ("seawolf", 3),
            ("sequential", 8),
            ("sf", 18),
            ("sheffield", 1),
            ("short", 5),
            ("sid", 12),
            ("sine", 6),
            ("sitar", 8),
            ("sn", 52),
            ("space", 18),
            ("speakspell", 12),
            ("speech", 7),
            ("speechless", 10),
            ("speedupdown", 9),
            ("stab", 23),
            ("stomp", 10),
            ("strgroove", 1),
            ("stringedchords", 1),
            ("strings", 1),
            ("sundance", 6),
            ("tabla", 26),
            ("tabla2", 46),
            ("tablex", 3),
            ("tacscan", 22),
            ("tech", 13),
            ("techno", 7),
            ("tink", 5),
            ("tok", 4),
            ("toys", 13),
            ("trump", 11),
            ("ul", 10),
            ("ulgab", 5),
            ("ultra", 5),
            ("v", 6),
            ("voodoo", 5),
            ("wind", 10),
            ("wobble", 1),
            ("world", 3),
            ("xmas", 1),
            ("yeah", 31),
        ];

        for (name, variants) in default_samples {
            self.samples.insert(
                name.to_string(),
                Sample {
                    name: name.to_string(),
                    variants,
                    path: PathBuf::new(), // Default samples don't have a real path
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_samples() {
        let db = SampleDatabase::with_defaults();
        assert!(db.exists("bd"));
        assert!(db.exists("sd"));
        assert!(db.exists("hh"));
        assert!(db.exists("arpy"));
    }

    #[test]
    fn test_prefix_search() {
        let db = SampleDatabase::with_defaults();
        let results = db.with_prefix("bd");
        assert!(!results.is_empty());
    }

    #[test]
    fn test_variant_check() {
        let db = SampleDatabase::with_defaults();
        // bd has 24 variants (0-23)
        assert!(db.variant_exists("bd", 0));
        assert!(db.variant_exists("bd", 23));
        assert!(!db.variant_exists("bd", 24));
    }
}
