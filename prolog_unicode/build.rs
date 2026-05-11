use std::env;
use std::fmt::Write;
use std::fs;
use std::path::Path;

fn main() {
    let out_dir = env::var_os("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("unicode_data.rs");
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .delimiter(b';')
        .from_path("data/UnicodeData.txt")
        .unwrap();
    let mut out = String::new();
    let records = rdr.records().collect::<Result<Vec<_>, _>>().unwrap();
    write!(out, "#[inline]\n").unwrap();
    write!(
        out,
        "pub const fn general_category(c: char) -> Option<GeneralCategory> {{\n"
    )
    .unwrap();
    write!(out, "    use GeneralCategory::*;\n\n").unwrap();
    write!(out, "    let gc = match c {{\n").unwrap();
    let mut iter = records.into_iter();
    // while let Some(first) = iter.next() {
    //     let code = &first[0];
    //     let name = &first[1];
    //     let gc = &first[2];
    //     if gc == "Cs" {
    //         continue;
    //     }
    //     if name.ends_with("First>") {
    //         let last = iter.next().unwrap();
    //         assert!(last[1].ends_with("Last>"), "{:?}", &last[1]);
    //         // let l = u32::from_str_radix(&first[0], 16).unwrap();
    //         // let u = u32::from_str_radix(&last[0], 16).unwrap();
    //         assert_eq!(first[2], last[2], "{:?}", (&first[2], &last[2]));
    //         let gc = &first[2];
    //         write!(
    //             out,
    //             "        '\\u{{{}}}'..='\\u{{{}}}' => {},\n",
    //             &first[0], &last[0], gc
    //         )
    //         .unwrap();
    //     } else {
    //         write!(out, "        '\\u{{{}}}' => {},\n", code, gc).unwrap();
    //     }
    // }
    let mut vec = Vec::new();
    let record = iter.next().unwrap();
    vec.push((
        record[0].to_owned(),
        record[0].to_owned(),
        record[2].to_owned(),
    ));
    while let Some(first) = iter.next() {
        let gc = &first[2];
        if gc == "Cs" {
            continue;
        }
        let prev = vec.last_mut().unwrap();
        if first[1].ends_with("First>") {
            let last = iter.next().unwrap();
            assert!(last[1].ends_with("Last>"), "{:?}", &last[1]);
            assert_eq!(first[2], last[2], "{:?}", (&first[2], &last[2]));
            let l = u32::from_str_radix(&prev.1, 16).unwrap();
            let u = u32::from_str_radix(&first[0], 16).unwrap();
            if l + 1 == u && prev.2 == first[2] {
                prev.1 = last[0].to_owned();
            } else {
                vec.push((
                    first[0].to_owned(),
                    last[0].to_owned(),
                    first[2].to_owned(),
                ));
            }
        } else {
            let l = u32::from_str_radix(&prev.1, 16).unwrap();
            let u = u32::from_str_radix(&first[0], 16).unwrap();
            if l + 1 == u && prev.2 == first[2] {
                prev.1 = first[0].to_owned();
            } else {
                vec.push((
                    first[0].to_owned(),
                    first[0].to_owned(),
                    first[2].to_owned(),
                ));
            }
        }
    }
    for (l, u, gc) in vec {
        if l == u {
            write!(out, "        '\\u{{{}}}' => {},\n", l, gc).unwrap();
        } else {
            write!(out, "        '\\u{{{}}}'..='\\u{{{}}}' => {},\n", l, u, gc)
                .unwrap();
        }
    }
    write!(out, "        _ => return None,\n").unwrap();
    write!(out, "    }};\n").unwrap();
    write!(out, "    Some(gc)\n").unwrap();
    write!(out, "}}\n").unwrap();
    fs::write(&dest_path, out).unwrap();
    println!("cargo::rerun-if-changed=data/UnicodeData.txt");
    println!("cargo::rerun-if-changed=build.rs");
}
