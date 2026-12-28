use std::io::{BufReader, Read};
use std::path::Path;
use std::fs::File;

fn compare_file_tokens(file1: &Path, file2: &Path) -> Result<bool, Box<dyn std::error::Error>> {
    let file1 = File::open(file1)?;
    let file2 = File::open(file2)?;
    let mut file1_handle = BufReader::new(file1); 
    let mut file2_handle = BufReader::new(file2); 

    //Jeg tror jeg lagde noe tokeniter greier for lenge siden... brukbart?
    let mut string1 = String::new();
    file1_handle.read_to_string(&mut string1)?;
    let tokens1: Vec<&str> = string1.split_whitespace().filter(|word| word.len() > 0).collect();

    let mut string2 = String::new();
    file2_handle.read_to_string(&mut string2)?;
    let tokens2: Vec<&str> = string2.split_whitespace().filter(|word| word.len() > 0).collect();

    Ok(tokens1==tokens2)
}

pub(crate) fn answer_path_for_output(out_path: &Path) -> std::path::PathBuf {
    if let Some(parent) = out_path.parent() {
        if parent.file_name().and_then(|n| n.to_str()) == Some("out") {
            if let Some(base) = parent.parent() {
                if let Some(file_name) = out_path.file_name() {
                    return base
                        .join("ans")
                        .join(Path::new(file_name).with_extension("ans"));
                }
            }
        }
    }
    out_path.with_extension("ans")
}

pub fn evaluate_output(out_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let test_name = String::from(out_path.file_stem().unwrap().to_str().unwrap());
    let ans_path = answer_path_for_output(out_path);
    if compare_file_tokens(out_path, &ans_path)? {
        println!("{} passed", test_name);
    } else {
        println!("{} failed", test_name);
    }
    Ok(())
}

pub fn evaluate_outputs(test_cases_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let separated = test_cases_dir.join("ans").is_dir();
    let ans_dir = if separated {
        test_cases_dir.join("ans")
    } else {
        test_cases_dir.to_path_buf()
    };

    for entry in ans_dir.read_dir()?.filter_map(|dir_entry| dir_entry.ok()) {
        if let Some(extension) = entry.path().extension() {
            if let Some("ans") = extension.to_str() { //Lager test for tilsvarende "out"-fil hver gang den finner en "ans"-fil
                let out_path = if separated {
                    test_cases_dir
                        .join("out")
                        .join(Path::new(entry.path().file_name().unwrap()).with_extension("out"))
                } else {
                    entry.path().with_extension("out")
                };
                evaluate_output(&out_path)?;
            }
        }
    }
    Ok(())
}
