use qnc_contracts::validate_ui_layout_contract_json;
use qnc_keyboard_shortcut::ShortcutCatalog;
use serde::Deserialize;

const PROJECT_LAYOUT_JSON: &str = include_str!("../../../contracts/ui/project.layout.json");
const KEYBOARD_SHORTCUTS_JSON: &str =
    include_str!("../../../contracts/qnc-keyboard-shortcuts.json");

#[derive(Debug, Clone)]
pub struct AppContracts {
    pub shell: ShellLayoutContract,
    pub project: ProjectLayoutContract,
    pub shortcuts: ShortcutCatalog,
    pub project_open_hint: Option<String>,
    /// The one desktop theme, for the public pieces the board places.
    pub theme: qnc_desktop_theme::Theme,
}

impl AppContracts {
    pub fn load_embedded() -> Result<Self, String> {
        Self::load_with(None)
    }

    /// As [`load_embedded`](Self::load_embedded), with the measures of the form's look put into the
    /// project layout (user 2026-11-16: the look editor of every form).
    pub fn load_with(look: Option<&qnc_form_look::FormLook>) -> Result<Self, String> {
        validate_layout_json("contracts/ui/shell.layout.json", &qnc_desktop_theme::shell_layout_json())?;
        validate_layout_json("contracts/ui/project.layout.json", PROJECT_LAYOUT_JSON)?;

        let shell = serde_json::from_str::<ShellLayoutContract>(&qnc_desktop_theme::shell_layout_json())
            .map_err(|error| format!("shell layout parse failed: {error}"))?;
        // The texts of the contract are codes, in the language of this computer (qnc-ui-text).
        let mut project = qnc_ui_text::resolve_contract(PROJECT_LAYOUT_JSON)?;
        qnc_style::dress(&mut project, "project");
        if let Some(look) = look {
            look.dress(&mut project);
        }
        let project = serde_json::from_value::<ProjectLayoutContract>(project)
            .map_err(|error| format!("project layout parse failed: {error}"))?;
        let shortcuts = ShortcutCatalog::from_json_str(KEYBOARD_SHORTCUTS_JSON)?;
        let project_open_hint = shortcuts.chord_hint("project", "project_open_selected");
        if project_open_hint.is_none() {
            return Err("keyboard catalog missing project_open_selected binding".to_string());
        }
        validate_metrics(&shell, &project)?;
        let desktop = serde_json::from_str::<qnc_desktop_theme::ShellLayoutContract>(&qnc_desktop_theme::shell_layout_json())
            .map_err(|error| format!("shell layout parse failed: {error}"))?;
        let theme = qnc_desktop_theme::Theme::from_contract(&desktop);
        Ok(Self { shell, project, shortcuts, project_open_hint, theme })
    }
}

fn validate_metrics(
    shell: &ShellLayoutContract,
    project: &ProjectLayoutContract,
) -> Result<(), String> {
    if shell.shell_metrics.footer_height <= 0.0
        || shell.shell_metrics.workspace_status_height <= 0.0
        || shell.shell_metrics.workspace_footer_columns == 0
    {
        return Err("shell metrics must be positive".to_string());
    }
    if shell.theme_metrics.font_ui <= 0.0
        || shell.theme_metrics.font_timecode <= 0.0
        || shell.theme_metrics.chrome_row_height <= 0.0
        || shell.theme_metrics.chrome_control_height <= 0.0
    {
        return Err("theme metrics must be positive".to_string());
    }
    if project.left_project_list.ready_text.trim().is_empty() {
        return Err("project list ready_text is required".to_string());
    }
    if project.right_settings_panel.field_min_width <= 0.0 {
        return Err("project settings field_min_width must be positive".to_string());
    }
    Ok(())
}

fn validate_layout_json(name: &str, contents: &str) -> Result<(), String> {
    let report = validate_ui_layout_contract_json(name, contents);
    if report.is_ok() {
        Ok(())
    } else {
        Err(report.errors.join("; "))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ShellLayoutContract {
    pub layout_id: String,
    pub shell_metrics: ShellMetrics,
    pub theme_metrics: ThemeMetrics,
    pub colors: ThemeColors,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ShellMetrics {
    pub footer_height: f32,
    pub workspace_status_height: f32,
    pub workspace_footer_columns: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThemeMetrics {
    pub font_ui: f32,
    pub font_timecode: f32,
    pub chrome_row_height: f32,
    pub chrome_pad_x: i8,
    pub chrome_pad_y: i8,
    pub chrome_control_height: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThemeColors {
    pub bg: [u8; 3],
    pub surface: [u8; 3],
    pub raised: [u8; 3],
    pub border: [u8; 3],
    pub text: [u8; 3],
    pub muted: [u8; 3],
    pub accent: [u8; 3],
    pub focus: [u8; 3],
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProjectLayoutContract {
    pub layout_id: String,
    pub board: BoardMetrics,
    pub left_project_list: ProjectListMetrics,
    pub right_settings_panel: SettingsPanelMetrics,
    /// The checkboxes of the AI box; the filmstrip one decides `artifacts.filmstrip`
    /// (user rule 2026-09-30).
    pub ai_switches: Vec<qnc_settings_switches::Switch>,
    pub pts_slots: PtsSlots,
    /// The Advanced settings as a schema (audit 2026-10-10: they lived as code here).
    pub advanced_settings: AdvancedSettings,
    /// The texts of the board (audit 2026-10-10: they lived as code here).
    pub texts: ProjectTexts,
}
pub use qnc_project_texts::{AdvancedGrid, AdvancedSection, AdvancedSettings, AdvancedTexts, AdvancedThen, ProjectTexts};

/// The one desktop board (`qnc-board`): Project fills the body and the right panel.
pub type BoardMetrics = qnc_board::BoardSizes;

#[derive(Debug, Clone, Deserialize)]
pub struct ProjectListMetrics {
    pub panel_pad: f32,
    pub title: String,
    pub title_row_height: f32,
    pub below_title_pad: f32,
    pub row_height: f32,
    pub row_gap: f32,
    pub delete_column_width: f32,
    pub column_gap: f32,
    pub empty_text: String,
    pub ready_text: String,
}

/// The measures of the settings panel (drawn by the piece `qnc-settings-rows`).
pub use qnc_settings_rows::PanelMetrics as SettingsPanelMetrics;

#[derive(Debug, Clone, Deserialize)]
pub struct PtsSlots {
    pub fixed_order: Vec<String>,
    pub scroll_order: Vec<String>,
}

#[cfg(test)]
mod look_tests {
    use super::*;

    #[test]
    fn the_looks_of_projects_and_settings_point_only_at_measures_the_contract_has() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for form in ["projects", "settings"] {
            let look = qnc_form_look::FormLook::load(&root, form, &["window_width"]).unwrap();
            AppContracts::load_with(Some(&look)).unwrap_or_else(|error| panic!("{form}: {error}"));
        }
    }
}

