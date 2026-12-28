mod fetch;
mod run;
mod test;

use std::path::{Path, PathBuf};

pub use fetch::fetch_test_cases;
pub use run::{run_input, run_inputs};
pub use test::{evaluate_outputs, evaluate_output};

pub fn in_dir(test_cases_dir: &Path) -> PathBuf {
    test_cases_dir.join("in")
}

pub fn out_dir(test_cases_dir: &Path) -> PathBuf {
    test_cases_dir.join("out")
}

pub fn ans_dir(test_cases_dir: &Path) -> PathBuf {
    test_cases_dir.join("ans")
}

pub fn organize_test_cases(test_cases_dir: &Path) -> std::io::Result<()> {
    for subdir in ["in", "out", "ans"] {
        std::fs::create_dir_all(test_cases_dir.join(subdir))?;
    }

    for entry in test_cases_dir.read_dir()?.filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let target_subdir = match path.extension().and_then(|ext| ext.to_str()) {
            Some("in") => Some("in"),
            Some("out") => Some("out"),
            Some("ans") => Some("ans"),
            _ => None,
        };
        if let Some(subdir) = target_subdir {
            if let Some(file_name) = path.file_name() {
                std::fs::rename(&path, test_cases_dir.join(subdir).join(file_name))?;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn organizes_and_evaluates_separated_test_case_dirs() {
        let base = std::env::temp_dir().join(format!("ktt_sep_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();

        std::fs::write(base.join("sample1.in"), "1 2\n").unwrap();
        std::fs::write(base.join("sample1.ans"), "3\n").unwrap();

        organize_test_cases(&base).unwrap();

        assert!(in_dir(&base).join("sample1.in").is_file());
        assert!(ans_dir(&base).join("sample1.ans").is_file());
        assert!(out_dir(&base).is_dir());

        assert_eq!(
            run::output_path_for_input(&in_dir(&base).join("sample1.in"), "out"),
            out_dir(&base).join("sample1.out")
        );
        assert_eq!(
            run::output_path_for_input(&in_dir(&base).join("sample1.in"), "ans"),
            ans_dir(&base).join("sample1.ans")
        );

        std::fs::write(out_dir(&base).join("sample1.out"), "3\n").unwrap();
        assert_eq!(
            test::answer_path_for_output(&out_dir(&base).join("sample1.out")),
            ans_dir(&base).join("sample1.ans")
        );

        evaluate_outputs(&base).unwrap();
        let _ = std::fs::remove_dir_all(&base);
    }
}
