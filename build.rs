use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=src");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(
        env::var("CARGO_MANIFEST_DIR").unwrap()
    );

    let src_dir = manifest_dir.join("src");

    let mut modules = String::new();
    let mut registry = String::new();

    for entry in fs::read_dir(src_dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();

        if !path.is_dir() {
            continue;
        }

        let name = entry.file_name();
        let name = name.to_string_lossy();

        let Some(year) = name
            .strip_prefix("days")
            .and_then(|value| value.parse::<u32>().ok())
        else {
            continue;
        };

        if year < 2015 {
            continue;
        }

        for file in fs::read_dir(&path).unwrap() {
            let file = file.unwrap();
            let file_path = file.path();

            let Some(file_name) = file_path
                .file_name()
                .and_then(|name| name.to_str())
            else {
                continue;
            };

            let Some(day) = file_name
                .strip_prefix("day")
                .and_then(|name| name.strip_suffix(".rs"))
                .and_then(|name| name.parse::<u32>().ok())
            else {
                continue;
            };

            if !(1..=25).contains(&day) {
                continue;
            }

            let module = format!("year{}_day{:02}", year, day);

            modules.push_str(&format!(
                "#[path = {:?}]\nmod {};\n",
                file_path, module
            ));

            registry.push_str(&format!(
                "({}, {}, 1) => Some({}::part1(input).to_string()),\n",
                year, day, module
            ));

            registry.push_str(&format!(
                "({}, {}, 2) => Some({}::part2(input).to_string()),\n",
                year, day, module
            ));
        }
    }

    let generated = format!(
        "
        {}

        pub fn solve(
            year: u32,
            day: u32,
            part: u32,
            input: &str
        ) -> Option<String> {{
            match (year, day, part) {{
                {}
                _ => None,
            }}
        }}
        ",
        modules,
        registry
    );

    fs::write(
        out_dir.join("solutions.rs"),
        generated
    )
    .unwrap();
}