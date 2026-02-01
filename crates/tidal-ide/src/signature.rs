//! Signature help for TidalCycles
//!
//! Provides function signature information when typing arguments.

use serde::{Deserialize, Serialize};
use tidal_analysis::AnalysisDatabase;
use tidal_core::Function;

/// A parameter in a signature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterInfo {
    /// Parameter label (name and type)
    pub label: String,
    /// Parameter documentation
    pub documentation: Option<String>,
}

/// A function signature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureInfo {
    /// The full signature label
    pub label: String,
    /// Signature documentation
    pub documentation: Option<String>,
    /// Parameters
    pub parameters: Vec<ParameterInfo>,
}

/// Signature help response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureHelp {
    /// Available signatures
    pub signatures: Vec<SignatureInfo>,
    /// Index of the active signature
    pub active_signature: usize,
    /// Index of the active parameter
    pub active_parameter: usize,
}

impl SignatureHelp {
    /// Create empty signature help
    pub fn empty() -> Self {
        Self {
            signatures: Vec::new(),
            active_signature: 0,
            active_parameter: 0,
        }
    }

    /// Create signature help from a function
    pub fn from_function(func: &Function, active_parameter: usize) -> Self {
        let params: Vec<ParameterInfo> = func
            .parameters
            .iter()
            .map(|p| ParameterInfo {
                label: format!("{}: {}", p.name, p.type_sig),
                documentation: p.description.clone(),
            })
            .collect();

        let sig = SignatureInfo {
            label: format!("{} :: {}", func.name, func.type_sig),
            documentation: func.documentation.clone(),
            parameters: params,
        };

        Self {
            signatures: vec![sig],
            active_signature: 0,
            active_parameter: active_parameter.min(func.parameters.len().saturating_sub(1)),
        }
    }
}

/// Get signature help for a function
pub fn signature_help(
    db: &AnalysisDatabase,
    function_name: &str,
    argument_index: usize,
) -> Option<SignatureHelp> {
    let func = db.functions.get(function_name)?;
    Some(SignatureHelp::from_function(func, argument_index))
}

/// Get signature help for an effect
pub fn effect_signature_help(
    db: &AnalysisDatabase,
    effect_name: &str,
) -> Option<SignatureHelp> {
    let effect = db.effects.get(effect_name)?;

    let label = if let Some(ref range) = effect.range {
        format!(
            "{} :: {} (range: {}-{}, default: {})",
            effect.name, effect.param_type, range.min, range.max, range.default
        )
    } else {
        format!("{} :: {}", effect.name, effect.param_type)
    };

    let sig = SignatureInfo {
        label,
        documentation: Some(effect.description.clone()),
        parameters: vec![ParameterInfo {
            label: format!("value: {}", effect.param_type),
            documentation: effect.range.as_ref().map(|r| {
                format!("Range: {} to {}, default: {}", r.min, r.max, r.default)
            }),
        }],
    };

    Some(SignatureHelp {
        signatures: vec![sig],
        active_signature: 0,
        active_parameter: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_signature() {
        let db = AnalysisDatabase::new();

        let help = signature_help(&db, "fast", 0);
        assert!(help.is_some());

        let help = help.unwrap();
        assert!(!help.signatures.is_empty());
        assert!(help.signatures[0].label.contains("fast"));
    }

    #[test]
    fn test_effect_signature() {
        let db = AnalysisDatabase::new();

        let help = effect_signature_help(&db, "gain");
        assert!(help.is_some());

        let help = help.unwrap();
        assert!(help.signatures[0].label.contains("gain"));
        assert!(help.signatures[0].label.contains("0")); // range includes 0
    }

    #[test]
    fn test_unknown_function() {
        let db = AnalysisDatabase::new();

        let help = signature_help(&db, "nonexistent", 0);
        assert!(help.is_none());
    }
}
