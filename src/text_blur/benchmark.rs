use super::*;
#[test]
#[ignore = "Five, seven, eight, nine, eleven or twelve local reference PNGs, in order, via SS_OCR_SAMPLES"]
fn mask_benchmark() {
    let paths = std::env::var_os("SS_OCR_SAMPLES").unwrap();
    let samples: Vec<_> = std::env::split_paths(&paths).collect();
    assert!(matches!(samples.len(), 5 | 7 | 8 | 9 | 11 | 12));
    for (k, path) in samples.iter().enumerate() {
        let mut decoder = png::Decoder::new(std::fs::File::open(path).unwrap());
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).unwrap();
        let bgra: Vec<_> = buf[..info.buffer_size()]
            .chunks_exact(info.color_type.samples())
            .flat_map(|p| [p[2], p[1], p[0], 255])
            .collect();
        let icons = [
            (34, 30),
            (103, 33),
            (390, 33),
            (441, 34),
            (728, 34),
            (780, 34),
            (1065, 34),
            (1115, 34),
            (1403, 34),
            (1453, 33),
            (37, 98),
            (100, 98),
            (168, 98),
            (234, 98),
            (297, 98),
            (370, 98),
            (439, 98),
            (491, 98),
            (28, 152),
            (157, 152),
            (265, 152),
            (386, 152),
            (567, 152),
            (680, 152),
            (815, 152),
            (934, 152),
            (1042, 152),
            (1137, 152),
            (1237, 152),
            (1322, 152),
            (1439, 152),
        ];
        let labels = [
            (153, 33),
            (275, 34),
            (486, 34),
            (876, 34),
            (1170, 34),
            (560, 100),
            (755, 100),
            (1030, 100),
            (66, 152),
            (199, 152),
            (314, 152),
            (424, 152),
            (613, 152),
            (719, 152),
            (887, 152),
            (973, 152),
            (1088, 152),
            (1180, 152),
            (1275, 152),
            (1376, 152),
        ];
        let extra = [
            (874, 252),
            (963, 252),
            (1118, 256),
            (1165, 256),
            (1210, 256),
            (1258, 256),
            (1311, 256),
            (1360, 256),
            (1412, 256),
            (1458, 256),
        ];
        let (labels, icons) = match k {
            0 => (labels.to_vec(), icons.to_vec()),
            1 => ([&labels[..5], &extra[..]].concat(), icons.to_vec()),
            2 => (
                vec![(944, 33), (1500, 258), (1565, 258), (1589, 258)],
                vec![
                    (31, 30),
                    (99, 34),
                    (385, 34),
                    (434, 34),
                    (718, 34),
                    (773, 34),
                    (1058, 34),
                    (1109, 34),
                    (1396, 34),
                    (1447, 34),
                    (1786, 34),
                    (32, 97),
                    (95, 98),
                    (162, 98),
                    (227, 98),
                    (294, 98),
                    (362, 98),
                    (431, 98),
                    (484, 98),
                    (22, 152),
                    (152, 152),
                    (261, 152),
                    (380, 152),
                    (561, 152),
                    (675, 152),
                    (805, 152),
                    (929, 152),
                    (1035, 152),
                    (1132, 152),
                    (1230, 152),
                    (1317, 152),
                    (1433, 152),
                    (1521, 152),
                    (1650, 152),
                    (1759, 152),
                    (1811, 152),
                ],
            ),
            3 => (
                vec![
                    (160, 44),
                    (235, 44),
                    (318, 44),
                    (131, 101),
                    (209, 101),
                    (314, 101),
                    (453, 101),
                    (587, 101),
                    (786, 101),
                    (835, 101),
                    (895, 101),
                    (944, 101),
                    (1134, 101),
                    (130, 136),
                    (254, 136),
                    (397, 136),
                    (584, 136),
                    (750, 136),
                    (926, 136),
                    (1107, 136),
                    (126, 171),
                    (178, 171),
                    (367, 171),
                    (462, 171),
                    (217, 229),
                    (365, 229),
                    (237, 309),
                    (427, 309),
                    (646, 309),
                    (789, 309),
                    (1026, 309),
                    (685, 339),
                    (1167, 460),
                    (234, 729),
                    (207, 1204),
                    (334, 1204),
                    (846, 1204),
                    (1162, 1204),
                ],
                vec![(123, 42), (123, 229), (183, 324), (122, 675)],
            ),
            11 => (vec![(289, 262)], vec![(290, 235), (290, 290)]),
            9 => (vec![], vec![(137, 525), (137, 562), (137, 599)]),
            10 => (
                vec![],
                vec![
                    (738, 43),
                    (127, 1837),
                    (1158, 1837),
                    (1213, 1837),
                    (127, 1900),
                    (268, 1900),
                    (389, 1900),
                    (1171, 1900),
                    (145, 1130),
                    (145, 1167),
                    (145, 1204),
                    (145, 1350),
                    (145, 1418),
                    (145, 1454),
                    (145, 1524),
                    (145, 1670),
                ],
            ),
            8 => (
                vec![
                    (266, 65),
                    (944, 124),
                    (306, 177),
                    (188, 351),
                    (527, 1204),
                    (665, 1204),
                    (704, 1204),
                    (1157, 1284),
                    (238, 1318),
                    (176, 1457),
                    (278, 1526),
                    (352, 1570),
                ],
                vec![
                    (410, 65),
                    (1155, 193),
                    (1204, 193),
                    (932, 427),
                    (140, 1099),
                    (140, 1133),
                    (140, 1167),
                    (140, 1201),
                    (140, 1238),
                    (136, 1416),
                    (140, 1457),
                    (140, 1491),
                    (140, 1525),
                    (137, 1569),
                    (177, 1569),
                    (220, 1569),
                    (263, 1569),
                    (305, 1569),
                ],
            ),
            7 => (
                vec![
                    (152, 1),
                    (261, 1),
                    (360, 1),
                    (207, 176),
                    (238, 365),
                    (369, 653),
                    (90, 762),
                    (168, 851),
                    (218, 851),
                ],
                vec![
                    (106, 109),
                    (106, 177),
                    (106, 214),
                    (106, 251),
                    (106, 365),
                    (106, 434),
                    (163, 471),
                    (163, 508),
                    (163, 545),
                    (88, 850),
                    (1120, 850),
                    (1264, 890),
                    (88, 906),
                    (228, 906),
                    (350, 906),
                    (1132, 906),
                ],
            ),
            5 => (
                vec![
                    (300, 2),
                    (555, 2),
                    (763, 2),
                    (1050, 2),
                    (1266, 2),
                    (889, 72),
                    (295, 1055),
                ],
                vec![],
            ),
            6 => (
                vec![
                    (485, 34),
                    (933, 34),
                    (1065, 34),
                    (174, 65),
                    (234, 97),
                    (365, 154),
                    (442, 154),
                    (332, 212),
                    (363, 212),
                    (1033, 213),
                    (850, 245),
                    (355, 334),
                    (435, 334),
                    (233, 392),
                    (356, 450),
                    (224, 565),
                    (301, 565),
                    (485, 565),
                    (602, 565),
                    (227, 680),
                    (306, 680),
                    (432, 808),
                ],
                vec![
                    (511, 156),
                    (571, 335),
                    (572, 450),
                    (771, 566),
                    (494, 680),
                    (675, 655),
                    (133, 745),
                    (1111, 745),
                    (1166, 745),
                    (1219, 745),
                    (133, 808),
                    (357, 808),
                    (478, 808),
                    (1178, 808),
                    (1097, 500),
                ],
            ),
            _ => (
                vec![
                    (94, 22),
                    (205, 22),
                    (149, 82),
                    (95, 176),
                    (99, 244),
                    (101, 309),
                    (88, 371),
                    (103, 437),
                    (84, 504),
                    (391, 93),
                    (470, 168),
                    (940, 165),
                    (1091, 165),
                    (479, 238),
                    (944, 235),
                    (1088, 235),
                    (484, 313),
                    (949, 302),
                    (550, 378),
                    (607, 443),
                    (429, 660),
                    (644, 660),
                    (852, 660),
                    (867, 702),
                    (442, 1235),
                    (802, 1235),
                    (1035, 1235),
                    (1155, 1235),
                ],
                vec![
                    (21, 23),
                    (50, 176),
                    (50, 244),
                    (50, 309),
                    (50, 371),
                    (50, 437),
                    (50, 504),
                    (387, 168),
                    (387, 238),
                    (387, 309),
                    (387, 379),
                    (387, 445),
                    (388, 661),
                    (388, 703),
                    (388, 740),
                    (541, 571),
                    (616, 569),
                    (710, 568),
                    (832, 568),
                    (923, 568),
                    (994, 568),
                    (1070, 568),
                ],
            ),
        };
        let steps = std::env::var("SS_ROUNDS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(7usize);
        let mut times = [vec![], vec![], vec![]];
        for pass in 0..=steps {
            for slot in 0..3 {
                let m = (pass + slot) % 3;
                let engine = [OcrEngine::Auto, OcrEngine::Tiny, OcrEngine::ViSynth][m];
                let start = std::time::Instant::now();
                let boxes = match engine {
                    OcrEngine::Auto => recognize(engine, &bgra, info.width, info.height),
                    _ => read_words(&bgra, info.width, info.height, engine == OcrEngine::ViSynth),
                }
                .unwrap();
                let ms = start.elapsed().as_secs_f64() * 1000.;
                if pass > 0 {
                    times[m].push(ms);
                    continue;
                }
                let hit = |&&(x, y): &&(i32, i32)| {
                    boxes
                        .iter()
                        .any(|b| x >= b.left && x < b.right && y >= b.top && y < b.bottom)
                };
                let missed: Vec<_> = labels.iter().filter(|p| !hit(p)).collect();
                let bad: Vec<_> = icons.iter().filter(hit).collect();
                if m == 0 && std::env::var_os("SS_STRICT_AUTO").is_some() {
                    assert!(bad.is_empty(), "icon hit on image {k}: {bad:?}");
                    let mut merged = boxes.clone();
                    merge_lines(&mut merged);
                    assert!(
                        !icons.iter().any(|&(x, y)| contains_point(&merged, x, y)),
                        "icon after merging on {k}"
                    );
                    if k == 9 || k == 10 {
                        check_ink(k + 1, &bgra, info.width as usize, &boxes, false);
                        check_ink(k + 1, &bgra, info.width as usize, &merged, true);
                    }
                    if std::env::var_os("SS_LOCAL_ICONS").is_some() {
                        let area = RECT {
                            left: 0,
                            top: 0,
                            right: info.width as i32,
                            bottom: info.height as i32,
                        };
                        let mut bad = vec![];
                        for &(x, y) in &icons {
                            let s = RECT {
                                left: (x - 17).max(0),
                                top: (y - 17).max(0),
                                right: (x + 17).min(area.right),
                                bottom: (y + 17).min(area.bottom),
                            };
                            if contains_point(&super::solo::find(&bgra, area, s), x, y) {
                                bad.push((x, y));
                            }
                        }
                        println!("local {k}: {bad:?}");
                        assert!(bad.is_empty(), "isolated icon hit {bad:?}");
                    }
                    if k == 11 {
                        // Independently exercise a local retry with no neighboring
                        // masks, even if the full-frame pass already found the 7.
                        let crop = RECT {
                            left: 0,
                            top: 0,
                            right: info.width as i32,
                            bottom: info.height as i32,
                        };
                        let sweep = RECT {
                            left: 267,
                            top: 240,
                            right: 320,
                            bottom: 284,
                        };
                        let solo = super::solo::find(&bgra, crop, sweep);
                        assert_eq!(solo.len(), 1);
                        for y in 245..280 {
                            for x in 275..312 {
                                if bgra[((y * info.width + x) * 4 + 1) as usize] > 100 {
                                    for regions in [&boxes, &merged, &solo] {
                                        assert!(
                                            contains_point(regions, x as i32, y as i32),
                                            "missed digit ink {x},{y}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                    if k == 8 {
                        for mark in [
                            (1163, 1275),
                            (1151, 1284),
                            (1162, 1284),
                            (170, 1456),
                            (182, 1456),
                        ] {
                            assert!(hit(&&mark), "missed accent or part of word: {mark:?}");
                        }
                    }
                    if k == 1 {
                        // Existing wordmark probes are text. Do not add a second
                        // edge mask over already segmented query words.
                        assert_eq!(
                            boxes
                                .iter()
                                .filter(|b| b.left <= 1118 && b.right > 1118 && b.bottom > 265)
                                .count(),
                            1
                        );
                    }
                    if k == 4 {
                        assert!(
                            !hit(&&(877, 570)) && !hit(&&(1081, 890)),
                            "preview icon or cursor hit"
                        );
                        assert!(hit(&&(1014, 302)), "missed 8");
                    }
                    assert!(missed.is_empty(), "missed on image {k}: {missed:?}");
                }
                println!(
                    "image {k} {engine:?} labels {}/{} icons {}/{} missed {missed:?} bad {bad:?}",
                    labels.len() - missed.len(),
                    labels.len(),
                    bad.len(),
                    icons.len()
                );
            }
        }
        for v in &mut times {
            v.sort_by(f64::total_cmp);
        }
        if steps > 0 {
            println!(
                "median {k} {:.1} {:.1} {:.1}",
                times[0][steps / 2],
                times[1][steps / 2],
                times[2][steps / 2]
            );
        }
    }
}

// Score all high-contrast ink in the annotated word, including accents,
// rather than assuming one covered point means that the word is hidden.
fn check_ink(image: usize, data: &[u8], stride: usize, boxes: &[RECT], block: bool) {
    let mut totals = [0; 4];
    let mut covered = [0; 4];
    for row in include_str!("coverage.csv").lines().skip(1) {
        let mut fields = row.split(',');
        let sample: usize = fields.next().unwrap().parse().unwrap();
        if sample != image {
            continue;
        }
        let group = match fields.next().unwrap() {
            "vi" => 0,
            "extra" => 1,
            "en" => 2,
            "num" => 3,
            _ => panic!("invalid group"),
        };
        let mut coords = fields.map(|x| x.parse::<usize>().unwrap());
        let (l, r, cy) = (
            coords.next().unwrap(),
            coords.next().unwrap(),
            coords.next().unwrap(),
        );
        let mut ink = 0;
        let mut lost = 0;
        for y in cy - 14..cy + 14 {
            for x in l..r {
                if data[(y * stride + x) * 4 + 1] <= 100 {
                    continue;
                }
                ink += 1;
                if !contains_point(boxes, x as i32, y as i32) {
                    lost += 1;
                }
            }
        }
        assert!(ink > 0, "empty label {row}");
        totals[group] += 1;
        if lost == 0 {
            covered[group] += 1;
        } else {
            println!("missed ink {row} {lost}/{ink}");
        }
    }
    println!("ink {image} block={block} {covered:?} / {totals:?}");
    assert_eq!(
        totals,
        if image == 10 {
            [9, 0, 0, 7]
        } else {
            [120, 123, 22, 12]
        }
    );
    assert_eq!(covered, totals);
}

fn contains_point(boxes: &[RECT], x: i32, y: i32) -> bool {
    boxes
        .iter()
        .any(|r| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
}

#[test]
#[ignore = "Vision Lab: SS_VISION_DIR with truth.json, SS_VISION_OUT new results file"]
fn vision_lab_export() {
    let engine = match std::env::var("SS_VISION_ENGINE").as_deref() {
        Ok("vi") => OcrEngine::ViSynth,
        Ok("tiny") => OcrEngine::Tiny,
        Ok("auto") | Err(_) => OcrEngine::Auto,
        _ => panic!("expected auto, vi or tiny"),
    };
    let root = std::path::PathBuf::from(std::env::var_os("SS_VISION_DIR").unwrap());
    let truth: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("truth.json")).unwrap()).unwrap();
    assert_eq!(truth["version"], 1);
    let mut results = Vec::new();
    for item in truth["samples"].as_array().unwrap() {
        let file = item["file"].as_str().unwrap();
        assert!(
            file.ends_with(".png")
                && file
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
        );
        let mut dec = png::Decoder::new(std::fs::File::open(root.join(file)).unwrap());
        dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut rd = dec.read_info().unwrap();
        let (w, h) = (rd.info().width, rd.info().height);
        assert_eq!(item["width"], w);
        assert_eq!(item["height"], h);
        let mut buf = vec![0; rd.output_buffer_size()];
        let info = rd.next_frame(&mut buf).unwrap();
        assert!(info.color_type.samples() >= 3);
        let data: Vec<_> = buf[..info.buffer_size()]
            .chunks_exact(info.color_type.samples())
            .flat_map(|p| [p[2], p[1], p[0], 255])
            .collect();
        let start = std::time::Instant::now();
        let boxes = recognize(engine, &data, w, h).unwrap();
        let micros = start.elapsed().as_micros() as u64;
        let rects: Vec<_> = boxes
            .iter()
            .map(|r| [r.left, r.top, r.right, r.bottom])
            .collect();
        let mut lines = boxes;
        merge_lines(&mut lines);
        let merged: Vec<_> = lines
            .iter()
            .map(|r| [r.left, r.top, r.right, r.bottom])
            .collect();
        results.push(serde_json::json!({
            "merged": merged,
            "file":file, "sha256":item["sha256"], "boxes":rects, "micros":micros
        }));
    }
    assert!(!results.is_empty());
    let output = std::fs::File::create_new(std::env::var_os("SS_VISION_OUT").unwrap()).unwrap();
    serde_json::to_writer(output, &results).unwrap();
}

// Like the overlay, measure the boxes, not the transcription.
#[test]
#[ignore = "Local WebHarness PNGs listed in SS_WEB_FIXTURES"]
fn web_short_words() {
    check_grid(OcrEngine::Auto);
}

#[test]
#[ignore = "Local WebHarness PNGs listed in SS_WEB_FIXTURES"]
fn vi_grid_digits() {
    check_grid(OcrEngine::ViSynth);
}

fn check_grid(engine: OcrEngine) {
    let mut missed = [0usize; 3];
    let mut samples = 0;
    for path in std::fs::read_to_string(std::env::var_os("SS_WEB_FIXTURES").unwrap())
        .unwrap()
        .lines()
    {
        let mut dec = png::Decoder::new(std::fs::File::open(path).unwrap());
        dec.set_transformations(png::Transformations::EXPAND);
        let mut rd = dec.read_info().unwrap();
        let mut buf = vec![0; rd.output_buffer_size()];
        let info = rd.next_frame(&mut buf).unwrap();
        assert_eq!((info.width, info.height), (800, 480));
        let data: Vec<_> = buf[..info.buffer_size()]
            .chunks_exact(info.color_type.samples())
            .flat_map(|p| [p[2], p[1], p[0], 255])
            .collect();
        let boxes = recognize(engine, &data, 800, 480).unwrap();
        for cell in 0..100 {
            let (x, y) = (cell % 10 * 80, cell / 10 * 48);
            let bg = if y < 240 { 255 } else { 24 };
            let (mut ink, mut hits) = (0, 0);
            for v in y..y + 48 {
                for u in x..x + 80 {
                    if data[(v * 800 + u) * 4 + 1].abs_diff(bg) > 80 {
                        ink += 1;
                        hits += usize::from(contains_point(&boxes, u as i32, v as i32));
                    }
                }
            }
            assert!(ink > 0);
            let group = match cell % 50 {
                40.. => 2,
                20..30 => 1,
                _ => 0,
            };
            missed[group] += usize::from(if group == 2 { hits > 0 } else { hits < ink });
        }
        samples += 1;
    }
    assert_eq!(samples, 12);
    println!("Web: missed words/digits and symbols hit: {missed:?}");
    if engine == OcrEngine::Auto {
        assert_eq!(missed, [0; 3]);
    }
    assert_eq!(&missed[1..], &[0, 0]);
}

#[test]
fn aligned_tail_preserves_blank_space_and_stops_at_the_button_edge() {
    let mut data = vec![255u8; 120 * 40 * 4];
    let mut fill = |l: usize, t: usize, right: usize, bottom: usize, color: [u8; 4]| {
        for y in t..bottom {
            for x in l..right {
                let i: usize = (y * 120 + x) * 4;
                data[i..i + 4].copy_from_slice(&color);
            }
        }
    };
    fill(5, 3, 110, 37, [225, 86, 0, 255]);
    for x in [23, 30, 45, 53] {
        fill(x, 14, x + 2, 26, [255; 4]);
        fill(x, 19, x + 6, 21, [255; 4]);
        fill(x + 4, 14, x + 6, 26, [255; 4]);
    }
    let anchor = RECT {
        left: 21,
        top: 12,
        right: 38,
        bottom: 28,
    };
    let mut boxes = vec![anchor];
    hybrid::recover_row_labels(&data, 120, &mut boxes);
    assert!(contains_point(&boxes, 46, 20));
    assert!(!contains_point(&boxes, 41, 20));
    assert!(!contains_point(&boxes, 110, 20));
}

#[test]
fn hollow_icon_is_not_a_zero_but_a_narrow_digit_survives() {
    let mut img = vec![255; 80 * 40 * 4];
    let mut boxes = Vec::new();
    for (cx, rx) in [(16, 8), (58, 5)] {
        for y in 0..40 {
            for x in 0..80 {
                let radius = ((x - cx) as f32 / rx as f32).powi(2) + ((y - 20) as f32 / 7.).powi(2);
                if (0.52..=1.05).contains(&radius) {
                    let i = ((y * 80 + x) * 4) as usize;
                    img[i..i + 3].fill(0);
                }
            }
        }
        boxes.push(RECT {
            left: cx - rx - 2,
            right: cx + rx + 3,
            top: 11,
            bottom: 30,
        });
    }
    hybrid::exclude_controls(&img, 80, &mut boxes);
    assert!(!contains_point(&boxes, 16, 20));
    assert!(contains_point(&boxes, 58, 20));
}

#[test]
#[ignore = "SS_BUTTON_DIR: two local exchange-rate screenshots, masked then original"]
fn button_labels_and_flags() {
    let root = std::path::PathBuf::from(std::env::var_os("SS_BUTTON_DIR").unwrap());
    let mut failures = vec![];
    for i in 0..2 {
        let mut dec =
            png::Decoder::new(std::fs::File::open(root.join(format!("button{i}.png"))).unwrap());
        dec.set_transformations(png::Transformations::EXPAND);
        let mut rd = dec.read_info().unwrap();
        let mut buf = vec![0; rd.output_buffer_size()];
        let info = rd.next_frame(&mut buf).unwrap();
        let data: Vec<_> = buf[..info.buffer_size()]
            .chunks_exact(info.color_type.samples())
            .flat_map(|p| [p[2], p[1], p[0], 255])
            .collect();
        let (dx, dy) = if i == 0 { (-40, 13) } else { (0, 0) };
        for engine in [OcrEngine::Auto, OcrEngine::ViSynth, OcrEngine::Tiny] {
            let mut boxes = recognize(engine, &data, info.width, info.height).unwrap();
            for block in [false, true] {
                if block {
                    merge_lines(&mut boxes);
                }
                let mut misses = 0;
                let mut flags = 0;
                for y in [348, 457, 565, 674, 783] {
                    for v in y - 30..y + 30 {
                        for u in 172..232 {
                            flags += usize::from(contains_point(&boxes, u + dx, v + dy));
                        }
                    }
                }
                for (l, t, right, bot) in [
                    (1116, 104, 1139, 136),
                    (1310, 100, if i == 0 { 1490 } else { 1620 }, 140),
                    (190, 878, 318, 917),
                    (1545, 878, 1675, 917),
                ] {
                    for y in t + dy..bot + dy {
                        for x in l + dx..right + dx {
                            if data[(y as usize * info.width as usize + x as usize) * 4 + 2] > 90
                                && !contains_point(&boxes, x, y)
                            {
                                misses += 1;
                            }
                        }
                    }
                }
                for (l, t, right, bot) in [
                    (1178, 109, 1205, 130),
                    (1626, 101, 1670, 142),
                    (325, 889, 353, 910),
                ] {
                    for y in t + dy..bot + dy {
                        assert!(
                            !(l + dx..right + dx).any(|x| contains_point(&boxes, x, y)),
                            "control {engine:?} {i}"
                        );
                    }
                }
                if i == 1 {
                    for row in [348, 457, 565, 674, 783] {
                        for y in row + 4..row + 28 {
                            for x in 250..379 {
                                if data[(y as usize * info.width as usize + x as usize) * 4 + 2]
                                    < 190
                                    && !contains_point(&boxes, x, y)
                                {
                                    misses += 1;
                                }
                            }
                        }
                    }
                }
                println!("button {i} {engine:?} block={block} misses={misses} flags={flags}");
                if misses + flags > 0 {
                    failures.push((i, block, misses, flags));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
#[ignore = "SS_BUTTON_DIR/button1.png unmasked exchange table"]
fn first_sweep_neighbours() {
    let root = std::path::PathBuf::from(std::env::var_os("SS_BUTTON_DIR").unwrap());
    let mut dec = png::Decoder::new(std::fs::File::open(root.join("button1.png")).unwrap());
    dec.set_transformations(png::Transformations::EXPAND);
    let mut rd = dec.read_info().unwrap();
    let mut buf = vec![0; rd.output_buffer_size()];
    let info = rd.next_frame(&mut buf).unwrap();
    let data: Vec<_> = buf[..info.buffer_size()]
        .chunks_exact(info.color_type.samples())
        .flat_map(|p| [p[2], p[1], p[0], 255])
        .collect();
    let mut missed = vec![];
    for engine in [OcrEngine::ViSynth, OcrEngine::Tiny, OcrEngine::Auto] {
        let boxes = recognize(engine, &data, info.width, info.height).unwrap();
        if !(103..138).all(|y| {
            (371..404).all(|x| {
                data[(y * info.width as usize + x) * 4 + 1] > 180
                    || contains_point(&boxes, x as i32, y as i32)
            })
        }) {
            missed.push(engine);
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}
