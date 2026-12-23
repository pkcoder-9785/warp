use std::collections::HashMap;
use std::fs;

use tempfile::TempDir;
use warp_cli::agent::RepositoryForge;
use warpui::App;

use super::super::AgentDriverOptions;
use super::*;
use crate::workspace::view::tests::initialize_app;

const FACTORY_SKILLS: &str = "skills";

#[test]
fn skill_sources_use_the_assigned_factory_forge() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        let temp = TempDir::new().unwrap();
        let root = temp.path().to_path_buf();
        fs::write(root.join("factory.yaml"), "").unwrap();
        fs::create_dir_all(root.join(FACTORY_SKILLS)).unwrap();
        fs::write(
            root.join("skills/shared.yaml"),
            "source: acme/shared\ninclude: [deploy]\n",
        )
        .unwrap();
        let mut options = AgentDriverOptions {
            working_dir: root,
            task_id: Some("01234567-89ab-cdef-0123-456789abcdef".parse().unwrap()),
            environment_variables: HashMap::from([(
                FACTORY_CODE_FORGE_ENV.into(),
                "GITLAB".into(),
            )]),
            snapshot_disabled: Some(true),
            ..Default::default()
        };
        options.workspace.factory_skill_dirs = Some(vec![FACTORY_SKILLS.into()]);
        let driver = app.update(|ctx| AgentDriver::create(options, ctx).unwrap());
        let foreground = driver.update(&mut app, |_, ctx| ctx.spawner());

        let discovery = AgentDriver::discover_skill_references(&foreground)
            .await
            .unwrap();
        let (batch, _) = discovery.plan_sources(&[]);

        let [request] = batch.repositories.as_slice() else {
            panic!("expected one skill source checkout: {batch:?}");
        };
        assert_eq!(request.source.code_forge, RepositoryForge::GitLab);
        assert_eq!(request.source.repo_owner, "acme");
        assert_eq!(request.source.repo_name, "shared");
    });
}
