//! SigmaOS pywebview — pywebview lightweight Python webview wrapper
#![forbid(unsafe_code)]

/// Runtime capability model for the pywebview component.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PywebviewRuntime {
    /// Primary interpreter/launcher present.
    pub runtime_present: bool,
    /// Detected language bindings/modules.
    pub bindings: Vec<String>,
}

impl PywebviewRuntime {
    /// Whether the runtime is usable.
    pub fn is_usable(&self) -> bool {
        self.runtime_present && !self.bindings.is_empty()
    }

    /// Environment exports for SigmaOS sessions.
    pub fn env_exports(&self) -> Vec<(String, String)> {
        let out = Vec::new();
        out
    }

    /// Render exports as KEY=VALUE lines.
    pub fn render_env(&self) -> String {
        self.env_exports().iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usable_requires_runtime_and_binding_aaa() {
        // Arrange
        let ok = PywebviewRuntime { runtime_present: true, bindings: vec!["x".into()] };
        let no_rt = PywebviewRuntime { runtime_present: false, bindings: vec!["x".into()] };
        // Act & Assert
        assert!(ok.is_usable());
        assert!(!no_rt.is_usable());
    }

    #[test]
    fn test_no_bindings_not_usable_aaa() {
        // Arrange
        let rt = PywebviewRuntime { runtime_present: true, bindings: vec![] };
        // Act & Assert
        assert!(!rt.is_usable());
    }

    #[test]
    fn test_render_env_format_aaa() {
        // Arrange
        let rt = PywebviewRuntime::default();
        // Act
        let out = rt.render_env();
        // Assert
        for line in out.lines() {
            assert!(line.contains('='));
        }
    }
}
