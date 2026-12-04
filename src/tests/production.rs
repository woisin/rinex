use crate::tests::toolkit::{generic_rinex_comparison, random_name};
use crate::*;
use std::path::Path;

fn testbench(path: &str) {
    println!("Parsing model \"{}\"", path);

    let model = if path.ends_with(".gz") {
        Rinex::from_gzip_file(path)
    } else {
        Rinex::from_file(path)
    };

    let model = model.unwrap();

    let tmp_path = format!("test-{}.rnx", random_name(5));
    model.to_file(&tmp_path).unwrap(); // test writer

    let dut = Rinex::from_file(&tmp_path).unwrap();

    // testbench
    generic_rinex_comparison(&dut, &model);
    println!("Formatting test passed for \"{}\"", path);

    // remove copy
    let _ = std::fs::remove_file(tmp_path);
}

#[test]
fn obs_v2() {
    let prefix = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join("OBS")
        .join("V2");
    // does not work well on very old rinex like V2/KOSG..
    for file in [
        "AJAC3550.21O",
        "aopr0010.17o",
        "barq071q.19o",
        "delf0010.21o",
        "npaz3550.21o",
        "rovn0010.21o",
        "wsra0010.21o",
        "zegv0010.21o",
    ] {
        let path = prefix.to_path_buf().join(file);

        let fullpath = path.to_string_lossy();
        testbench(fullpath.as_ref());
    }
}

#[test]
fn obs_v3() {
    let folder = env!("CARGO_MANIFEST_DIR").to_owned() + "/data/OBS/V3/";
    for file in std::fs::read_dir(folder).unwrap() {
        let fp = file.unwrap();
        let fp = fp.path();
        let fp_str = fp.to_string_lossy().to_string();

        // skipping a few files: although formatting looks very nice
        // all of those were encoded by receivers running some sort of software

        // for this one: test does work, but our verification method is incorrect
        // OBS RINEX garantees epoch up to 1e-3s, while we seem to test strict Eq,
        // which is 1e-9 in hifitime
        if fp_str.ends_with("240506_glacier_station.obs.gz") {
            continue;
        }

        // Same thing, receiver encoded, with weirdly rounded epochs/timestamps
        // and we are too strict at verification
        if fp_str.ends_with("gps_10MSps.23O.gz") {
            continue;
        }
        if fp_str.ends_with("GEOP092I.24o.gz") {
            continue;
        }
        if fp_str.ends_with("gps.23O.gz") {
            continue;
        }

        testbench(fp.to_str().unwrap());
    }
}

#[test]
fn meteo_v2() {
    let folder = env!("CARGO_MANIFEST_DIR").to_owned() + "/data/MET/V2/";
    for file in std::fs::read_dir(folder).unwrap() {
        let fp = file.unwrap();
        let fp = fp.path();
        testbench(fp.to_str().unwrap());
    }
}

#[test]
fn meteo_v3() {
    let folder = env!("CARGO_MANIFEST_DIR").to_owned() + "/data/MET/V3/";
    for file in std::fs::read_dir(folder).unwrap() {
        let fp = file.unwrap();
        let fp = fp.path();
        testbench(fp.to_str().unwrap());
    }
}

#[test]
fn meteo_v4() {
    let folder = env!("CARGO_MANIFEST_DIR").to_owned() + "/data/MET/V4/";
    for file in std::fs::read_dir(folder).unwrap() {
        let fp = file.unwrap();
        let fp = fp.path();
        testbench(fp.to_str().unwrap());
    }
}

#[test]
fn clocks_v2() {
    let folder = env!("CARGO_MANIFEST_DIR").to_owned() + "/data/CLK/V2/";
    for file in std::fs::read_dir(folder).unwrap() {
        let fp = file.unwrap();
        let fp = fp.path();
        testbench(fp.to_str().unwrap());
    }
}

#[test]
fn nav_v2() {
    let folder = env!("CARGO_MANIFEST_DIR").to_owned() + "/data/NAV/V2/";
    for file in std::fs::read_dir(folder).unwrap() {
        let fp = file.unwrap();
        let fp = fp.path();
        testbench(fp.to_str().unwrap());
    }
}

#[test]
fn nav_v3() {
    let folder = env!("CARGO_MANIFEST_DIR").to_owned() + "/data/NAV/V3/";
    for file in std::fs::read_dir(folder).unwrap() {
        let fp = file.unwrap();
        let fp = fp.path();
        testbench(fp.to_str().unwrap());
    }
}

#[test]
#[ignore]
fn nav_v4() {
    let folder = env!("CARGO_MANIFEST_DIR").to_owned() + "/data/NAV/V4/";
    for file in std::fs::read_dir(folder).unwrap() {
        let fp = file.unwrap();
        let fp = fp.path();
        testbench(fp.to_str().unwrap());
    }
}

#[test]
fn clocks_v3() {
    let folder = env!("CARGO_MANIFEST_DIR").to_owned() + "/data/CLK/V3/";
    for file in std::fs::read_dir(folder).unwrap() {
        let fp = file.unwrap().path();
        let name = fp.to_string_lossy().to_string();
        if name.ends_with(".gz") {
            testbench(&name);
        }
    }
}

/// Data lines (after END OF HEADER) must be reproduced byte for byte
/// (trailing blanks ignored) for files that follow the standard layout.
#[test]
fn clocks_data_lines_identical() {
    use std::io::Read;
    let base = env!("CARGO_MANIFEST_DIR").to_owned() + "/data/CLK/";
    for (path, gz) in [
        ("V2/COD20352.CLK", false),
        ("V3/COD0MGXFIN_20241280000_01D_30S_CLK.CLK.gz", true),
    ] {
        let full = base.clone() + path;
        let rnx = if gz {
            Rinex::from_gzip_file(&full).unwrap()
        } else {
            Rinex::from_file(&full).unwrap()
        };
        let tmp = format!("test-{}.clk", random_name(5));
        rnx.to_file(&tmp).unwrap();

        let body = |txt: &str| -> Vec<String> {
            txt.lines()
                .skip_while(|l| !l.contains("END OF HEADER"))
                .skip(1)
                .map(|l| l.trim_end().to_string())
                .collect()
        };
        let mut orig = String::new();
        if gz {
            flate2::read::GzDecoder::new(std::fs::File::open(&full).unwrap())
                .read_to_string(&mut orig)
                .unwrap();
        } else {
            orig = std::fs::read_to_string(&full).unwrap();
        }
        let out = std::fs::read_to_string(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        // record ordering may differ from the original file: compare sorted
        let (mut a, mut b) = (body(&orig), body(&out));
        a.sort();
        b.sort();
        assert_eq!(a.len(), b.len(), "{}: line count", path);
        for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
            assert_eq!(x, y, "{}: data line {}", path, i);
        }
    }
}
