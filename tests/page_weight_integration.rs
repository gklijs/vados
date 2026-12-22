//! `check --output --weight` reports what a first visit to each published page
//! downloads, and `pageWeightBudget` turns heavy pages into warnings.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Site(PathBuf);

impl Site {
    fn new(main_json: &str) -> Self {
        let root = std::env::temp_dir().join(format!("vados_page_weight_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("images")).unwrap();
        let write = |path: &str, contents: &str| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        };
        write("source/main.json", main_json);
        write("source/menu.json", r#"{"mainMenu":[],"socials":[]}"#);
        write(
            "source/page.json",
            r#"{"title":"Home","content":"<p>Home</p>"}"#,
        );
        Site(root)
    }

    fn vados(&self, args: &[&str]) -> (bool, String) {
        let path = |p: &str| self.0.join(p);
        let mut command = Command::new(env!("CARGO_BIN_EXE_vados"));
        command.args(args);
        let output = command
            .arg("--source")
            .arg(path("source"))
            .arg("--img-source")
            .arg(path("images"))
            .args(destination_args(args[0], &path("public")))
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        (output.status.success(), text)
    }
}

fn destination_args(command: &str, public: &Path) -> [String; 2] {
    let flag = if command == "generate" {
        "--destination"
    } else {
        "--output"
    };
    [flag.to_string(), public.to_string_lossy().into_owned()]
}

impl Drop for Site {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_report_lists_every_page_and_the_budget_warns_without_failing() {
    let site = Site::new(
        r#"{"siteTitle":"Test","jsFiles":[],"cssFiles":[],"footerContent":"<p>Footer</p>","pageWeightBudget":1}"#,
    );
    let (generated, text) = site.vados(&["generate"]);
    assert!(generated, "{text}");

    let (passed, text) = site.vados(&["check", "--weight"]);
    assert!(passed, "budget warnings never fail the check: {text}");
    assert!(
        text.contains("page weight: what a first visit downloads"),
        "{text}"
    );
    assert!(text.contains("1 page(s): median"), "{text}");
    assert!(text.contains("estimated CO2e per visit"), "{text}");
    assert!(
        text.contains("warning page weighs more than the pageWeightBudget set in main.json"),
        "{text}"
    );
    assert!(text.contains("budget 0.0 kB"), "{text}");

    // Without --weight there's no report, but the budget is still checked.
    let (_, text) = site.vados(&["check"]);
    assert!(!text.contains("page weight:"), "{text}");
    assert!(text.contains("pageWeightBudget"), "{text}");
}

#[test]
fn weight_needs_an_output_to_weigh() {
    let output = Command::new(env!("CARGO_BIN_EXE_vados"))
        .args(["check", "--source", "s", "--img-source", "i", "--weight"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--output"));
}
