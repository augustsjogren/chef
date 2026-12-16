use std::process::Command;

fn chef() -> Command {
    Command::new(env!("CARGO_BIN_EXE_chef"))
}

#[test]
fn help_lists_commands() {
    let output = chef().arg("--help").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("import"));
    assert!(stdout.contains("serve"));
}

#[test]
fn status_uses_configured_kitchen() {
    let dir = tempfile::tempdir().unwrap();
    let kitchen = dir.path().join("kitchen");
    std::fs::create_dir_all(kitchen.join("skills")).unwrap();

    let output = chef()
        .arg("status")
        .env("CHEF_KITCHEN", &kitchen)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("skills 0"));
}

#[test]
fn status_hints_when_kitchen_missing() {
    let dir = tempfile::tempdir().unwrap();
    let output = chef()
        .arg("status")
        .env("CHEF_KITCHEN", dir.path().join("nope"))
        .output()
        .unwrap();
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("no kitchen"), "stderr: {stderr}");
    assert!(stderr.contains("CHEF_KITCHEN"), "stderr: {stderr}");
}

#[cfg(unix)]
#[test]
fn bootstrap_links_bundled_skills_without_kitchen_copies() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let kitchen = dir.path().join("kitchen");
    std::fs::create_dir_all(kitchen.join("skills")).unwrap();
    std::fs::create_dir_all(&home).unwrap();

    let output = chef()
        .args(["bootstrap", "--harness", "claude-user"])
        .env("HOME", &home)
        .env("CHEF_KITCHEN", &kitchen)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for name in ["chef", "chef-add-skill"] {
        let link = home.join(".claude/skills").join(name);
        let target = std::fs::read_link(&link).unwrap();
        // Skills are embedded in the binary and written under ~/.chef, so
        // release builds work without a clone of this repository.
        let expected = home.canonicalize().unwrap().join(".chef/bootstrap/skills");
        assert_eq!(target, expected.join(name));
        let body = std::fs::read_to_string(target.join("SKILL.md")).unwrap();
        assert!(body.contains(&format!("name: {name}")));
    }
}

#[test]
fn refresh_skills_rewrites_bundled_skills_without_linking() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let stale = home.join(".chef/bootstrap/skills/chef/SKILL.md");
    std::fs::create_dir_all(stale.parent().unwrap()).unwrap();
    std::fs::write(&stale, "stale").unwrap();

    let output = chef()
        .arg("refresh-skills")
        .env("HOME", &home)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(std::fs::read_to_string(&stale)
        .unwrap()
        .contains("name: chef"));
    assert!(home
        .join(".chef/bootstrap/skills/chef-add-skill/SKILL.md")
        .is_file());
    assert!(!home.join(".cursor").exists());
}

#[test]
fn help_lists_update_not_prep() {
    let output = chef().arg("--help").output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("update"));
    assert!(!stdout.contains("prep"));
    assert!(!stdout.contains("refresh-skills"));
}

#[cfg(unix)]
#[test]
fn serve_link_with_items_links_only_those_items() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let kitchen = dir.path().join("kitchen");
    for name in ["picked", "skipped"] {
        let skill = kitchen.join("skills").join(name);
        std::fs::create_dir_all(&skill).unwrap();
        std::fs::write(skill.join("SKILL.md"), format!("---\nname: {name}\n---\n")).unwrap();
    }
    std::fs::create_dir_all(kitchen.join("rules")).unwrap();
    std::fs::write(kitchen.join("rules/skipped-rule.md"), "rule").unwrap();
    std::fs::create_dir_all(&home).unwrap();

    let output = chef()
        .args(["serve", "link", "claude-user", "skills/picked"])
        .env("HOME", &home)
        .env("CHEF_KITCHEN", &kitchen)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let skills = home.join(".claude/skills");
    assert_eq!(
        std::fs::read_link(skills.join("picked")).unwrap(),
        kitchen.canonicalize().unwrap().join("skills/picked")
    );
    assert!(std::fs::symlink_metadata(skills.join("skipped")).is_err());
    assert!(std::fs::symlink_metadata(home.join(".claude/rules/skipped-rule.md")).is_err());
    assert!(!home.join(".claude/CLAUDE.md").exists());
}

#[test]
fn serve_link_rejects_unknown_item() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let kitchen = dir.path().join("kitchen");
    std::fs::create_dir_all(kitchen.join("skills/real")).unwrap();
    std::fs::write(
        kitchen.join("skills/real/SKILL.md"),
        "---\nname: real\n---\n",
    )
    .unwrap();
    std::fs::create_dir_all(&home).unwrap();

    let output = chef()
        .args(["serve", "link", "claude-user", "skills/real", "skills/typo"])
        .env("HOME", &home)
        .env("CHEF_KITCHEN", &kitchen)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("skills/typo"));
    assert!(std::fs::symlink_metadata(home.join(".claude/skills/real")).is_err());
}
