//! TidalCycles built-in function database
//!
//! Contains definitions of all TidalCycles functions with their
//! signatures, documentation, and parameter information.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A function parameter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parameter {
    /// Parameter name
    pub name: String,
    /// Haskell type signature
    pub type_sig: String,
    /// Parameter description
    pub description: Option<String>,
}

/// A TidalCycles function definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Function {
    /// Function name
    pub name: String,
    /// Full Haskell type signature
    pub type_sig: String,
    /// Short description
    pub description: String,
    /// Detailed documentation
    pub documentation: Option<String>,
    /// Function parameters
    pub parameters: Vec<Parameter>,
    /// Example usage
    pub examples: Vec<String>,
    /// Category (e.g., "pattern", "transformation", "effect")
    pub category: String,
}

/// Database of TidalCycles functions
#[derive(Debug, Clone, Default)]
pub struct FunctionDatabase {
    functions: HashMap<String, Function>,
}

impl FunctionDatabase {
    /// Create a new empty function database
    pub fn new() -> Self {
        Self {
            functions: HashMap::new(),
        }
    }

    /// Load the built-in function database
    pub fn builtin() -> Self {
        let mut db = Self::new();
        db.load_builtin_functions();
        db
    }

    /// Get a function by name
    pub fn get(&self, name: &str) -> Option<&Function> {
        self.functions.get(name)
    }

    /// Get all functions
    pub fn all(&self) -> impl Iterator<Item = &Function> {
        self.functions.values()
    }

    /// Get functions matching a prefix
    pub fn with_prefix(&self, prefix: &str) -> Vec<&Function> {
        self.functions
            .values()
            .filter(|f| f.name.starts_with(prefix))
            .collect()
    }

    /// Get functions by category
    pub fn by_category(&self, category: &str) -> Vec<&Function> {
        self.functions
            .values()
            .filter(|f| f.category == category)
            .collect()
    }

    /// Find similar function names (for typo detection)
    pub fn find_similar(&self, name: &str, max_distance: usize) -> Vec<&Function> {
        self.functions
            .values()
            .filter(|f| levenshtein_distance(&f.name, name) <= max_distance)
            .collect()
    }

    fn load_builtin_functions(&mut self) {
        // Pattern constructors
        self.add_function(Function {
            name: "sound".into(),
            type_sig: "Pattern String -> ControlPattern".into(),
            description: "Specify the sound/sample to play".into(),
            documentation: Some(
                "The sound function takes a pattern of sample names and creates a control pattern. \
                Sample names can include a colon followed by a number to select a specific sample variant."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "pat".into(),
                type_sig: "Pattern String".into(),
                description: Some("Pattern of sample names".into()),
            }],
            examples: vec![
                r#"d1 $ sound "bd sd""#.into(),
                r#"d1 $ sound "bd:2 sd:1""#.into(),
            ],
            category: "pattern".into(),
        });

        self.add_function(Function {
            name: "s".into(),
            type_sig: "Pattern String -> ControlPattern".into(),
            description: "Shorthand for sound".into(),
            documentation: Some("Alias for the sound function.".into()),
            parameters: vec![Parameter {
                name: "pat".into(),
                type_sig: "Pattern String".into(),
                description: Some("Pattern of sample names".into()),
            }],
            examples: vec![r#"d1 $ s "bd sd""#.into()],
            category: "pattern".into(),
        });

        self.add_function(Function {
            name: "note".into(),
            type_sig: "Pattern Note -> ControlPattern".into(),
            description: "Specify pitch as a note pattern".into(),
            documentation: Some(
                "The note function creates a pattern of pitches. Notes can be specified as \
                numbers (MIDI notes) or note names (c, d, e, etc.)."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "pat".into(),
                type_sig: "Pattern Note".into(),
                description: Some("Pattern of notes".into()),
            }],
            examples: vec![
                r#"d1 $ note "0 4 7" # s "superpiano""#.into(),
                r#"d1 $ note "c e g" # s "superpiano""#.into(),
            ],
            category: "pattern".into(),
        });

        self.add_function(Function {
            name: "n".into(),
            type_sig: "Pattern Int -> ControlPattern".into(),
            description: "Select sample variant by number".into(),
            documentation: Some(
                "The n function selects which sample variant to play from a folder. \
                Equivalent to using :n in the sample name."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "pat".into(),
                type_sig: "Pattern Int".into(),
                description: Some("Pattern of sample numbers".into()),
            }],
            examples: vec![r#"d1 $ s "bd" # n "0 1 2 3""#.into()],
            category: "pattern".into(),
        });

        // Transformations
        self.add_function(Function {
            name: "fast".into(),
            type_sig: "Pattern Time -> Pattern a -> Pattern a".into(),
            description: "Speed up a pattern".into(),
            documentation: Some(
                "The fast function speeds up a pattern by a given factor. \
                For example, fast 2 will play the pattern twice as fast."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "factor".into(),
                    type_sig: "Pattern Time".into(),
                    description: Some("Speed factor".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to speed up".into()),
                },
            ],
            examples: vec![
                r#"d1 $ fast 2 $ sound "bd sd""#.into(),
                r#"d1 $ fast "2 4" $ sound "bd sd""#.into(),
            ],
            category: "transformation".into(),
        });

        self.add_function(Function {
            name: "slow".into(),
            type_sig: "Pattern Time -> Pattern a -> Pattern a".into(),
            description: "Slow down a pattern".into(),
            documentation: Some(
                "The slow function slows down a pattern by a given factor. \
                For example, slow 2 will play the pattern at half speed."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "factor".into(),
                    type_sig: "Pattern Time".into(),
                    description: Some("Slow factor".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to slow down".into()),
                },
            ],
            examples: vec![r#"d1 $ slow 2 $ sound "bd sd hh cp""#.into()],
            category: "transformation".into(),
        });

        self.add_function(Function {
            name: "rev".into(),
            type_sig: "Pattern a -> Pattern a".into(),
            description: "Reverse a pattern".into(),
            documentation: Some("The rev function reverses a pattern.".into()),
            parameters: vec![Parameter {
                name: "pat".into(),
                type_sig: "Pattern a".into(),
                description: Some("Pattern to reverse".into()),
            }],
            examples: vec![r#"d1 $ rev $ sound "bd sd hh cp""#.into()],
            category: "transformation".into(),
        });

        self.add_function(Function {
            name: "every".into(),
            type_sig: "Int -> (Pattern a -> Pattern a) -> Pattern a -> Pattern a".into(),
            description: "Apply a function every n cycles".into(),
            documentation: Some(
                "The every function applies a transformation every n cycles. \
                For example, every 4 rev will reverse the pattern every 4th cycle."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "n".into(),
                    type_sig: "Int".into(),
                    description: Some("Number of cycles".into()),
                },
                Parameter {
                    name: "f".into(),
                    type_sig: "Pattern a -> Pattern a".into(),
                    description: Some("Transformation to apply".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to transform".into()),
                },
            ],
            examples: vec![r#"d1 $ every 4 rev $ sound "bd sd hh cp""#.into()],
            category: "transformation".into(),
        });

        self.add_function(Function {
            name: "jux".into(),
            type_sig: "(Pattern a -> Pattern a) -> Pattern a -> Pattern a".into(),
            description: "Apply function to one speaker".into(),
            documentation: Some(
                "The jux function applies a transformation to the right speaker only, \
                creating a stereo effect."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "f".into(),
                    type_sig: "Pattern a -> Pattern a".into(),
                    description: Some("Transformation to apply".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to transform".into()),
                },
            ],
            examples: vec![r#"d1 $ jux rev $ sound "bd sd hh cp""#.into()],
            category: "transformation".into(),
        });

        self.add_function(Function {
            name: "chop".into(),
            type_sig: "Int -> Pattern a -> Pattern a".into(),
            description: "Chop samples into pieces".into(),
            documentation: Some(
                "The chop function cuts each sample into the given number of parts, \
                allowing them to be manipulated independently."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "n".into(),
                    type_sig: "Int".into(),
                    description: Some("Number of pieces".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to chop".into()),
                },
            ],
            examples: vec![r#"d1 $ chop 16 $ sound "arpy""#.into()],
            category: "transformation".into(),
        });

        self.add_function(Function {
            name: "striate".into(),
            type_sig: "Int -> Pattern a -> Pattern a".into(),
            description: "Cut samples into parts and interlace".into(),
            documentation: Some(
                "The striate function cuts samples into parts and interlaces them, \
                creating a granular effect."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "n".into(),
                    type_sig: "Int".into(),
                    description: Some("Number of parts".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to striate".into()),
                },
            ],
            examples: vec![r#"d1 $ striate 16 $ sound "arpy""#.into()],
            category: "transformation".into(),
        });

        self.add_function(Function {
            name: "hurry".into(),
            type_sig: "Pattern Rational -> Pattern a -> Pattern a".into(),
            description: "Speed up pattern and increase pitch".into(),
            documentation: Some(
                "The hurry function speeds up the pattern and raises the pitch accordingly, \
                like speeding up a record."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "factor".into(),
                    type_sig: "Pattern Rational".into(),
                    description: Some("Speed/pitch factor".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to hurry".into()),
                },
            ],
            examples: vec![r#"d1 $ hurry 2 $ sound "bd sd""#.into()],
            category: "transformation".into(),
        });

        // Pattern combinators
        self.add_function(Function {
            name: "stack".into(),
            type_sig: "[Pattern a] -> Pattern a".into(),
            description: "Stack patterns to play simultaneously".into(),
            documentation: Some(
                "The stack function layers patterns on top of each other \
                so they play at the same time."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "pats".into(),
                type_sig: "[Pattern a]".into(),
                description: Some("List of patterns to stack".into()),
            }],
            examples: vec![r#"d1 $ stack [sound "bd sd", sound "hh*4"]"#.into()],
            category: "combinator".into(),
        });

        self.add_function(Function {
            name: "cat".into(),
            type_sig: "[Pattern a] -> Pattern a".into(),
            description: "Concatenate patterns sequentially".into(),
            documentation: Some(
                "The cat function plays patterns one after another, \
                each taking one cycle."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "pats".into(),
                type_sig: "[Pattern a]".into(),
                description: Some("List of patterns to concatenate".into()),
            }],
            examples: vec![r#"d1 $ cat [sound "bd sd", sound "hh cp"]"#.into()],
            category: "combinator".into(),
        });

        self.add_function(Function {
            name: "fastcat".into(),
            type_sig: "[Pattern a] -> Pattern a".into(),
            description: "Concatenate patterns in one cycle".into(),
            documentation: Some(
                "The fastcat function plays all patterns within a single cycle, \
                squeezing them together."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "pats".into(),
                type_sig: "[Pattern a]".into(),
                description: Some("List of patterns".into()),
            }],
            examples: vec![r#"d1 $ fastcat [sound "bd", sound "sd", sound "hh"]"#.into()],
            category: "combinator".into(),
        });

        self.add_function(Function {
            name: "randcat".into(),
            type_sig: "[Pattern a] -> Pattern a".into(),
            description: "Randomly select from patterns each cycle".into(),
            documentation: Some(
                "The randcat function randomly selects one of the given patterns \
                to play each cycle."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "pats".into(),
                type_sig: "[Pattern a]".into(),
                description: Some("List of patterns to choose from".into()),
            }],
            examples: vec![r#"d1 $ randcat [sound "bd*2", sound "sd cp"]"#.into()],
            category: "combinator".into(),
        });

        // Randomness
        self.add_function(Function {
            name: "rand".into(),
            type_sig: "Fractional a => Pattern a".into(),
            description: "Random values between 0 and 1".into(),
            documentation: Some(
                "The rand function generates a continuous pattern of random values \
                between 0 and 1."
                    .into(),
            ),
            parameters: vec![],
            examples: vec![r#"d1 $ sound "bd*8" # gain rand"#.into()],
            category: "random".into(),
        });

        self.add_function(Function {
            name: "irand".into(),
            type_sig: "Int -> Pattern Int".into(),
            description: "Random integers".into(),
            documentation: Some(
                "The irand function generates random integers from 0 to n-1.".into(),
            ),
            parameters: vec![Parameter {
                name: "n".into(),
                type_sig: "Int".into(),
                description: Some("Upper bound (exclusive)".into()),
            }],
            examples: vec![r#"d1 $ sound "arpy*8" # n (irand 16)"#.into()],
            category: "random".into(),
        });

        self.add_function(Function {
            name: "choose".into(),
            type_sig: "[a] -> Pattern a".into(),
            description: "Randomly choose from a list".into(),
            documentation: Some(
                "The choose function randomly selects one element from the given list \
                for each event."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "xs".into(),
                type_sig: "[a]".into(),
                description: Some("List to choose from".into()),
            }],
            examples: vec![r#"d1 $ sound "bd*4" # speed (choose [0.5, 1, 2])"#.into()],
            category: "random".into(),
        });

        self.add_function(Function {
            name: "degrade".into(),
            type_sig: "Pattern a -> Pattern a".into(),
            description: "Randomly drop events".into(),
            documentation: Some(
                "The degrade function randomly removes events from a pattern \
                with 50% probability."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "pat".into(),
                type_sig: "Pattern a".into(),
                description: Some("Pattern to degrade".into()),
            }],
            examples: vec![r#"d1 $ degrade $ sound "bd*8""#.into()],
            category: "random".into(),
        });

        self.add_function(Function {
            name: "degradeBy".into(),
            type_sig: "Double -> Pattern a -> Pattern a".into(),
            description: "Randomly drop events with probability".into(),
            documentation: Some(
                "The degradeBy function randomly removes events from a pattern \
                with the given probability."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "prob".into(),
                    type_sig: "Double".into(),
                    description: Some("Probability of dropping (0-1)".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to degrade".into()),
                },
            ],
            examples: vec![r#"d1 $ degradeBy 0.9 $ sound "bd*8""#.into()],
            category: "random".into(),
        });

        // Control
        self.add_function(Function {
            name: "d1".into(),
            type_sig: "ControlPattern -> IO ()".into(),
            description: "Play pattern on channel 1".into(),
            documentation: Some(
                "The d1 function sends a pattern to the first orbit (channel 1). \
                There are d1 through d16 available."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "pat".into(),
                type_sig: "ControlPattern".into(),
                description: Some("Pattern to play".into()),
            }],
            examples: vec![r#"d1 $ sound "bd sd""#.into()],
            category: "control".into(),
        });

        // Add d2-d16
        for i in 2..=16 {
            self.add_function(Function {
                name: format!("d{}", i),
                type_sig: "ControlPattern -> IO ()".into(),
                description: format!("Play pattern on channel {}", i),
                documentation: Some(format!(
                    "The d{} function sends a pattern to orbit {}.",
                    i, i
                )),
                parameters: vec![Parameter {
                    name: "pat".into(),
                    type_sig: "ControlPattern".into(),
                    description: Some("Pattern to play".into()),
                }],
                examples: vec![format!(r#"d{} $ sound "bd sd""#, i)],
                category: "control".into(),
            });
        }

        self.add_function(Function {
            name: "hush".into(),
            type_sig: "IO ()".into(),
            description: "Silence all patterns".into(),
            documentation: Some("The hush function silences all playing patterns.".into()),
            parameters: vec![],
            examples: vec!["hush".into()],
            category: "control".into(),
        });

        self.add_function(Function {
            name: "solo".into(),
            type_sig: "Int -> IO ()".into(),
            description: "Solo a specific channel".into(),
            documentation: Some(
                "The solo function mutes all channels except the specified one.".into(),
            ),
            parameters: vec![Parameter {
                name: "n".into(),
                type_sig: "Int".into(),
                description: Some("Channel number to solo".into()),
            }],
            examples: vec!["solo 1".into()],
            category: "control".into(),
        });

        self.add_function(Function {
            name: "unsolo".into(),
            type_sig: "Int -> IO ()".into(),
            description: "Unsolo a channel".into(),
            documentation: Some("The unsolo function unmutes all channels.".into()),
            parameters: vec![Parameter {
                name: "n".into(),
                type_sig: "Int".into(),
                description: Some("Channel number".into()),
            }],
            examples: vec!["unsolo 1".into()],
            category: "control".into(),
        });

        self.add_function(Function {
            name: "mute".into(),
            type_sig: "Int -> IO ()".into(),
            description: "Mute a channel".into(),
            documentation: Some("The mute function silences a specific channel.".into()),
            parameters: vec![Parameter {
                name: "n".into(),
                type_sig: "Int".into(),
                description: Some("Channel number to mute".into()),
            }],
            examples: vec!["mute 1".into()],
            category: "control".into(),
        });

        self.add_function(Function {
            name: "unmute".into(),
            type_sig: "Int -> IO ()".into(),
            description: "Unmute a channel".into(),
            documentation: Some("The unmute function unmutes a specific channel.".into()),
            parameters: vec![Parameter {
                name: "n".into(),
                type_sig: "Int".into(),
                description: Some("Channel number to unmute".into()),
            }],
            examples: vec!["unmute 1".into()],
            category: "control".into(),
        });

        self.add_function(Function {
            name: "setcps".into(),
            type_sig: "Rational -> IO ()".into(),
            description: "Set cycles per second (tempo)".into(),
            documentation: Some(
                "The setcps function sets the tempo in cycles per second. \
                Default is 0.5625 (135 BPM with 4 beats per cycle)."
                    .into(),
            ),
            parameters: vec![Parameter {
                name: "cps".into(),
                type_sig: "Rational".into(),
                description: Some("Cycles per second".into()),
            }],
            examples: vec!["setcps 1".into(), "setcps 0.5".into()],
            category: "control".into(),
        });

        // Structure
        self.add_function(Function {
            name: "struct".into(),
            type_sig: "Pattern Bool -> Pattern a -> Pattern a".into(),
            description: "Apply rhythmic structure".into(),
            documentation: Some(
                "The struct function applies a boolean pattern as a rhythmic structure \
                to another pattern."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "boolpat".into(),
                    type_sig: "Pattern Bool".into(),
                    description: Some("Boolean pattern for structure".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to structure".into()),
                },
            ],
            examples: vec![r#"d1 $ struct "t f t t f" $ sound "bd""#.into()],
            category: "structure".into(),
        });

        self.add_function(Function {
            name: "euclid".into(),
            type_sig: "Int -> Int -> Pattern a -> Pattern a".into(),
            description: "Apply Euclidean rhythm".into(),
            documentation: Some(
                "The euclid function distributes n events evenly over k steps \
                using the Euclidean algorithm."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "n".into(),
                    type_sig: "Int".into(),
                    description: Some("Number of events".into()),
                },
                Parameter {
                    name: "k".into(),
                    type_sig: "Int".into(),
                    description: Some("Number of steps".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to apply rhythm to".into()),
                },
            ],
            examples: vec![r#"d1 $ euclid 3 8 $ sound "bd""#.into()],
            category: "structure".into(),
        });

        // Accumulation
        self.add_function(Function {
            name: "iter".into(),
            type_sig: "Int -> Pattern a -> Pattern a".into(),
            description: "Shift pattern start each cycle".into(),
            documentation: Some(
                "The iter function shifts the starting point of a pattern \
                progressively over the given number of cycles."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "n".into(),
                    type_sig: "Int".into(),
                    description: Some("Number of cycles for full rotation".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to iterate".into()),
                },
            ],
            examples: vec![r#"d1 $ iter 4 $ sound "bd sd hh cp""#.into()],
            category: "accumulation".into(),
        });

        self.add_function(Function {
            name: "ply".into(),
            type_sig: "Pattern Int -> Pattern a -> Pattern a".into(),
            description: "Repeat each event".into(),
            documentation: Some(
                "The ply function repeats each event the given number of times, \
                fitting them into the original timespan."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "n".into(),
                    type_sig: "Pattern Int".into(),
                    description: Some("Number of repetitions".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Pattern to repeat".into()),
                },
            ],
            examples: vec![r#"d1 $ ply 3 $ sound "bd sd""#.into()],
            category: "accumulation".into(),
        });

        self.add_function(Function {
            name: "off".into(),
            type_sig: "Time -> (Pattern a -> Pattern a) -> Pattern a -> Pattern a".into(),
            description: "Layer delayed transformed copy".into(),
            documentation: Some(
                "The off function layers the original pattern with a delayed, \
                transformed copy."
                    .into(),
            ),
            parameters: vec![
                Parameter {
                    name: "t".into(),
                    type_sig: "Time".into(),
                    description: Some("Delay time".into()),
                },
                Parameter {
                    name: "f".into(),
                    type_sig: "Pattern a -> Pattern a".into(),
                    description: Some("Transformation for copy".into()),
                },
                Parameter {
                    name: "pat".into(),
                    type_sig: "Pattern a".into(),
                    description: Some("Original pattern".into()),
                },
            ],
            examples: vec![r#"d1 $ off 0.125 (# speed 2) $ sound "bd sd""#.into()],
            category: "accumulation".into(),
        });
    }

    fn add_function(&mut self, func: Function) {
        self.functions.insert(func.name.clone(), func);
    }
}

/// Calculate Levenshtein distance between two strings
fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let a_len = a_chars.len();
    let b_len = b_chars.len();

    if a_len == 0 {
        return b_len;
    }
    if b_len == 0 {
        return a_len;
    }

    let mut matrix = vec![vec![0; b_len + 1]; a_len + 1];

    for i in 0..=a_len {
        matrix[i][0] = i;
    }
    for j in 0..=b_len {
        matrix[0][j] = j;
    }

    for i in 1..=a_len {
        for j in 1..=b_len {
            let cost = if a_chars[i - 1] == b_chars[j - 1] {
                0
            } else {
                1
            };
            matrix[i][j] = (matrix[i - 1][j] + 1)
                .min(matrix[i][j - 1] + 1)
                .min(matrix[i - 1][j - 1] + cost);
        }
    }

    matrix[a_len][b_len]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_database() {
        let db = FunctionDatabase::builtin();
        assert!(db.get("sound").is_some());
        assert!(db.get("fast").is_some());
        assert!(db.get("slow").is_some());
    }

    #[test]
    fn test_prefix_search() {
        let db = FunctionDatabase::builtin();
        let results = db.with_prefix("fa");
        assert!(results.iter().any(|f| f.name == "fast"));
        assert!(results.iter().any(|f| f.name == "fastcat"));
    }

    #[test]
    fn test_levenshtein() {
        assert_eq!(levenshtein_distance("fast", "fastt"), 1);
        assert_eq!(levenshtein_distance("fast", "fat"), 1);
        assert_eq!(levenshtein_distance("fast", "fast"), 0);
    }

    #[test]
    fn test_find_similar() {
        let db = FunctionDatabase::builtin();
        let similar = db.find_similar("fastt", 1);
        assert!(similar.iter().any(|f| f.name == "fast"));
    }
}
