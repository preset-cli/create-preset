use super::init::{resolve_creation_source, CreationSource};
use crate::apply::{plan_apply, publish_additions, resolve_target};
use crate::error::{PresetError, Result};
use crate::preset::{materialize_preset_plan, override_include};
use serde_json::json;
use std::io::IsTerminal;

pub fn apply_command(
    target: String,
    source: String,
    include: Vec<String>,
    dry_run: bool,
) -> Result<()> {
    let mut preset = match resolve_creation_source(Some(&source))? {
        CreationSource::Config(plan) => plan,
        _ => {
            return Err(PresetError::ValidationError(
                "apply requires a preset JSON config, not a generator or bare repository"
                    .to_string(),
            ))
        }
    };
    override_include(&mut preset, include)?;
    let cwd = std::fs::canonicalize(std::env::current_dir()?)?;
    let root = resolve_target(&cwd, &target)?;
    // Even a dry run needs generated files to detect conflicts. Keep them outside the target directory.
    let temporary = tempfile::tempdir()?;
    let staged = temporary.path().join("output");
    materialize_preset_plan(&preset, &staged)?;
    let mut plan = plan_apply(&staged, &root)?;
    let interactive = !dry_run && std::io::stdin().is_terminal() && std::io::stderr().is_terminal();
    let labels = crate::i18n::messages();
    for conflict in std::mem::take(&mut plan.conflicts) {
        if let Some(update) = crate::apply::propose_update(&staged, &root, &conflict.path) {
            if update.unchanged() {
                plan.skip.push(conflict.path);
                continue;
            }
            if interactive {
                let choice = dialoguer::Select::new()
                    .with_prompt(format!("{:?}", conflict.path))
                    .items(&labels.apply_json_choices)
                    .default(0)
                    .interact_opt()
                    .map_err(crate::ui::dialoguer_error)?;
                match choice {
                    Some(0) => plan.skip.push(conflict.path),
                    Some(1) => plan.updates.push(update),
                    _ => return Err(PresetError::UserCancelled),
                }
                continue;
            }
        }
        plan.conflicts.push(conflict);
    }
    if !dry_run && plan.conflicts.is_empty() {
        publish_additions(&staged, &root, &plan)?;
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "target": root, "dryRun": dry_run, "source": preset,
            "add": plan.add, "skip": plan.skip, "conflicts": plan.conflicts,
            "merge": plan.updates.iter().map(|update| &update.path).collect::<Vec<_>>(),
        }))?
    );
    if !plan.conflicts.is_empty() {
        return Err(PresetError::ValidationError(
            "Apply has conflicts; no target files were changed".to_string(),
        ));
    }
    Ok(())
}
