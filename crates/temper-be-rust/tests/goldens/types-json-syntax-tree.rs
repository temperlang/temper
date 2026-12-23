use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            {
                let list: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("[]".to_string()),
                    Arc::new(" [] ".to_string()),
                    Arc::new(" [ ] ".to_string()),
                    Arc::new("[1]".to_string()),
                    Arc::new("null".to_string()),
                ]);
                let length = temper_core::ListedTrait::len(&list);
                let mut i: i32 = 0;
                while i < length {
                    let s = temper_core::ListedTrait::get(&list, i);
                    i = i.wrapping_add(1);
                    let json_value = (|| {
                        Ok::<_, temper_core::Error>(Some(temper_std::json::parse_json(s.clone())?))
                    })()
                    .unwrap_or(None);
                    println!(
                        "`{s}` is empty array: {}",
                        json_value.is_some() && temper_core::is::<temper_std::json::JsonArray>(
                            json_value.clone().unwrap(),
                        ) && temper_core::ListedTrait::is_empty(
                            &temper_core::cast::<temper_std::json::JsonArray>(
                                json_value.clone().unwrap(),
                            )
                            .unwrap()
                            .elements(),
                        )
                    );
                }
            }
            {
                let list2: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("[".to_string()),
                    Arc::new("]".to_string()),
                    Arc::new("[,]".to_string()),
                    Arc::new("[]]".to_string()),
                    Arc::new("[1,]".to_string()),
                    Arc::new("[1,,2]".to_string()),
                ]);
                let length2 = temper_core::ListedTrait::len(&list2);
                let mut i2: i32 = 0;
                while i2 < length2 {
                    let s2 = temper_core::ListedTrait::get(&list2, i2);
                    i2 = i2.wrapping_add(1);
                    let mut bubbled = false;
                    let p = temper_std::json::JsonSyntaxTreeProducer::new();
                    temper_std::json::parse_json_to_producer(
                        s2.clone(),
                        temper_std::json::JsonProducer::new(p.clone()),
                    );
                    if p.to_json_syntax_tree().is_err() {
                        {
                            bubbled = true;
                        };
                    }
                    let error = p.json_error();
                    println!(
                        "`{s2}` has{} error: {}",
                        if bubbled { "" } else { " no" },
                        error
                            .clone()
                            .unwrap_or_else(|| Arc::new("MISSING ERROR".to_string()))
                    );
                }
            }
            let select_code_points = Arc::new(
                "\0\u{1}\u{2}\u{3}\u{4}\u{5}\u{6}\u{7}\u{8}\t\n\u{b}\u{c}\r\u{e}\u{f}\u{10}\u{11}\u{12}\u{13}\u{14}\u{15}\u{16}\u{17}\u{18}\u{19}\u{1a}\u{1b}\u{1c}\u{1d}\u{1e}\u{1f} -𐀀--퟿  \u{85}"
                    .to_string(),
            );
            {
                let p2 = temper_std::json::JsonTextProducer::new(Some(
                    temper_std::json::InterchangeContext::new(
                        temper_std::json::NullInterchangeContext::instance(),
                    ),
                ));
                p2.string_value(select_code_points.clone());
                println!(
                    "string with select code points: {}",
                    p2.to_json_string()
                        .unwrap_or_else(|_| Arc::new("?!".to_string()))
                );
            }
            {
                let p3 = temper_std::json::JsonTextProducer::new(Some(
                    temper_std::json::InterchangeContext::new(
                        temper_std::json::NullInterchangeContext::instance(),
                    ),
                ));
                p3.start_object();
                let int_or_null_adapter: temper_std::json::OrNullJsonAdapter<i32> =
                    temper_std::json::OrNullJsonAdapter::new(
                        temper_std::json::int32_json_adapter(),
                    );
                let x: Option<i32> = None;
                let y: Option<i32> = Some(123);
                p3.object_key("x");
                int_or_null_adapter
                    .encode_to_json(x, temper_std::json::JsonProducer::new(p3.clone()));
                p3.object_key("y");
                int_or_null_adapter
                    .encode_to_json(y, temper_std::json::JsonProducer::new(p3.clone()));
                p3.end_object();
                println!("{}", p3.to_json_string()?);
            }
            {
                let s3 = Arc::new("{\"x\":null,\"y\":123,\"z\":123456789012}".to_string());
                let ast = temper_std::json::parse_json(s3.clone())?;
                let obj = temper_core::cast::<temper_std::json::JsonObject>(ast.clone())
                    .ok_or_else(temper_core::Error::new)?;
                let x_ast = obj.property_value_or_bubble("x")?;
                let y_ast = obj.property_value_or_bubble("y")?;
                println!(
                    "for x, got JSON null: {}",
                    temper_core::is::<temper_std::json::JsonNull>(x_ast.clone())
                );
                println!(
                    "for y, got JSON numeric: {}",
                    temper_core::is::<temper_std::json::JsonNumeric>(y_ast.clone())
                );
                let int_or_null_adapter2: temper_std::json::OrNullJsonAdapter<i32> =
                    temper_std::json::OrNullJsonAdapter::new(
                        temper_std::json::int32_json_adapter(),
                    );
                let x2 = int_or_null_adapter2.decode_from_json(
                    x_ast.clone(),
                    temper_std::json::InterchangeContext::new(
                        temper_std::json::NullInterchangeContext::instance(),
                    ),
                )?;
                let y2 = int_or_null_adapter2.decode_from_json(
                    y_ast.clone(),
                    temper_std::json::InterchangeContext::new(
                        temper_std::json::NullInterchangeContext::instance(),
                    ),
                )?;
                println!("x ?? -1 -> {}", x2.unwrap_or(-1));
                println!("y ?? -1 -> {}", y2.unwrap_or(-1));
                let z_ast = obj.property_value_or_bubble("z")?;
                let int64_or_null_adapter: temper_std::json::OrNullJsonAdapter<i64> =
                    temper_std::json::OrNullJsonAdapter::new(
                        temper_std::json::int64_json_adapter(),
                    );
                let z = int64_or_null_adapter.decode_from_json(
                    z_ast.clone(),
                    temper_std::json::InterchangeContext::new(
                        temper_std::json::NullInterchangeContext::instance(),
                    ),
                )?;
                println!("z ?? -1 -> {}", z.unwrap_or(-1));
            }
            let normal_json = temper_std::json::JsonTextProducer::new(None);
            temper_std::json::parse_json_to_producer(
                "{\n  \"foo\": \"bar\",\n  \"baz\": [\n    \"boo\",\n    { \"f\": 1, \"a\": null, \"r\": 123.0 }\n  ]\n}\n",
                temper_std::json::JsonProducer::new(normal_json.clone()),
            );
            println!("Normalized:");
            println!("{}", normal_json.to_json_string()?);
            {
                let list3: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("\"\"".to_string()),
                    Arc::new("\"abc\"".to_string()),
                    Arc::new("\"😀é中\"".to_string()),
                    Arc::new("{\"😀\":\"中\"}".to_string()),
                    Arc::new("\"/\"".to_string()),
                    Arc::new("\"\\/\"".to_string()),
                    Arc::new("\"a\\\"b\"".to_string()),
                    Arc::new("\"\\\"\"".to_string()),
                    Arc::new("\"\\\\\"".to_string()),
                    Arc::new("\"a\\\\\"".to_string()),
                    Arc::new("\"\\\\a\"".to_string()),
                    Arc::new("\"a\\\\b\\/c\\b\\f\\n\\r\\t\"".to_string()),
                    Arc::new("\"\\u0041\\u00e9\\u4e2d\"".to_string()),
                    Arc::new("\"\\u00E9\\u00e9\"".to_string()),
                    Arc::new("\"ab\\u0063\"".to_string()),
                    Arc::new("\"\\uD83D\\uDE00\"".to_string()),
                    Arc::new("\"\\ud83d\\ude00\"".to_string()),
                    Arc::new("\"\\uD83D\\uDE00x\"".to_string()),
                    Arc::new("\"x\\uD83D\\uDE00\"".to_string()),
                    Arc::new("[\"a\",\"b\\n\",\"\"]".to_string()),
                    Arc::new("{\"a\\nb\":\"c\\td\"}".to_string()),
                    Arc::new("{\"\\u0041\":1}".to_string()),
                    Arc::new("{\"\":1,\"\":\"\"}".to_string()),
                    Arc::new("\"abc\" ".to_string()),
                ]);
                let length3 = temper_core::ListedTrait::len(&list3);
                let mut i3: i32 = 0;
                while i3 < length3 {
                    let s4 = temper_core::ListedTrait::get(&list3, i3);
                    i3 = i3.wrapping_add(1);
                    println!("`{s4}` -> {}", parse_outcome(s4.clone()));
                }
            }
            {
                let list4: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("\"abc".to_string()),
                    Arc::new("\"".to_string()),
                    Arc::new("\"a\\".to_string()),
                    Arc::new("\"\\".to_string()),
                    Arc::new("\"\\u".to_string()),
                    Arc::new("\"\\u00\"".to_string()),
                    Arc::new("\"\\u004\"x".to_string()),
                    Arc::new("\"\\u12\"".to_string()),
                    Arc::new("\"\\u12g4\"".to_string()),
                    Arc::new("\"a\\x\"".to_string()),
                    Arc::new("\"\\U0041\"".to_string()),
                    Arc::new("\"\\0\"".to_string()),
                    Arc::new("\"abc\"def".to_string()),
                    Arc::new("{\"a\\".to_string()),
                    Arc::new("{\"a".to_string()),
                    Arc::new("{\"".to_string()),
                    Arc::new("{\"a\":\"b".to_string()),
                ]);
                let length4 = temper_core::ListedTrait::len(&list4);
                let mut i4: i32 = 0;
                while i4 < length4 {
                    let s5 = temper_core::ListedTrait::get(&list4, i4);
                    i4 = i4.wrapping_add(1);
                    println!("`{s5}` -> {}", parse_outcome(s5.clone()));
                }
            }
            {
                let list5: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("[\"abc, \"def\"]".to_string()),
                    Arc::new("{\"a:1, \"b\":2}".to_string()),
                    Arc::new("{\"a\":\"b, \"c\":\"d\"}".to_string()),
                    Arc::new("\"a\\\\\\\"b\"".to_string()),
                    Arc::new("[\"a\\\\\", \"b\"]".to_string()),
                    Arc::new("{\"a\\\\\":\"\\\\\"}".to_string()),
                    Arc::new("{\"a\\\"\":1}".to_string()),
                    Arc::new("[\"x\",\"a\\\"b\"]".to_string()),
                    Arc::new("\"a\"b\"".to_string()),
                    Arc::new("{\"a\"x\"b\":1}".to_string()),
                ]);
                let length5 = temper_core::ListedTrait::len(&list5);
                let mut i5: i32 = 0;
                while i5 < length5 {
                    let s6 = temper_core::ListedTrait::get(&list5, i5);
                    i5 = i5.wrapping_add(1);
                    println!("`{s6}` -> {}", parse_outcome(s6.clone()));
                }
            }
            {
                let sb = Arc::new(std::sync::RwLock::new(String::new()));
                {
                    let mut k: i32 = 0;
                    while k < 1000 {
                        temper_core::string::builder::append(&sb, Arc::new("ab".to_string()));
                        k = k.wrapping_add(1);
                    }
                }
                let ab = temper_core::string::builder::to_string(&sb);
                let sb2 = Arc::new(std::sync::RwLock::new(String::new()));
                {
                    let mut k2: i32 = 0;
                    while k2 < 300 {
                        temper_core::string::builder::append(&sb2, Arc::new("é中😀".to_string()));
                        k2 = k2.wrapping_add(1);
                    }
                }
                let wide = temper_core::string::builder::to_string(&sb2);
                let long_cases: temper_core::List<temper_core::List<Arc<String>>> = Arc::new(vec![
                    Arc::new(vec![
                        Arc::new("plain".to_string()),
                        Arc::new(format!("\"{ab}\"")),
                        ab.clone(),
                    ]),
                    Arc::new(vec![
                        Arc::new("escape at the end".to_string()),
                        Arc::new(format!("\"{ab}\\n\"")),
                        Arc::new(format!("{ab}\n")),
                    ]),
                    Arc::new(vec![
                        Arc::new("escape at the start".to_string()),
                        Arc::new(format!("\"\\t{ab}\"")),
                        Arc::new(format!("\t{ab}")),
                    ]),
                    Arc::new(vec![
                        Arc::new("escaped quote between".to_string()),
                        Arc::new(format!("\"{ab}\\\"{ab}\"")),
                        Arc::new(format!("{ab}\"{ab}")),
                    ]),
                    Arc::new(vec![
                        Arc::new("non-ASCII".to_string()),
                        Arc::new(format!("\"{wide}\"")),
                        wide.clone(),
                    ]),
                    Arc::new(vec![
                        Arc::new("non-ASCII and an escape".to_string()),
                        Arc::new(format!("\"{wide}\\u00e9{wide}\"")),
                        Arc::new(format!("{wide}é{wide}")),
                    ]),
                ]);
                {
                    let length6 = temper_core::ListedTrait::len(&long_cases);
                    let mut i6: i32 = 0;
                    while i6 < length6 {
                        let c: temper_core::List<Arc<String>> =
                            temper_core::ListedTrait::get(&long_cases, i6);
                        i6 = i6.wrapping_add(1);
                        let tree = (|| {
                            Ok::<_, temper_core::Error>(Some(
                                temper_std::json::parse_json(temper_core::ListedTrait::get(&c, 1))?,
                            ))
                        })()
                        .unwrap_or(None);
                        let key_tree = (|| {
                            Ok::<_, temper_core::Error>(Some(temper_std::json::parse_json(Arc::new(
                                format!("{{{}:0}}", temper_core::ListedTrait::get(&c, 1)),
                            ))?,))
                        })()
                        .unwrap_or(None);
                        println!(
                            "long, {}: {}, as a key: {}",
                            temper_core::ListedTrait::get(&c, 0),
                            tree.is_some() && temper_core::is::<temper_std::json::JsonString>(
                                tree.clone().unwrap(),
                            ) && temper_core::cast::<temper_std::json::JsonString>(
                                tree.clone().unwrap(),
                            )
                            .unwrap()
                            .content() == temper_core::ListedTrait::get(&c, 2),
                            key_tree.is_some() && temper_core::is::<temper_std::json::JsonObject>(
                                key_tree.clone().unwrap(),
                            ) && temper_core::MappedTrait::has(
                                &temper_core::cast::<temper_std::json::JsonObject>(
                                    key_tree.clone().unwrap(),
                                )
                                .unwrap()
                                .properties(),
                                temper_core::ListedTrait::get(&c, 2),
                            )
                        );
                    }
                }
                println!(
                    "long, unclosed: {}",
                    parse_outcome(Arc::new(format!("\"{ab}")))
                );
                let bad_escape = parse_outcome(Arc::new(format!("\"{ab}\\x{ab}\"")));
                println!(
                    "long, bad escape: {}",
                    bad_escape.as_str()
                        == format!("error: Expected escape sequence, but got `{ab}\"`").as_str()
                );
            }
            {
                let list6: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("0".to_string()),
                    Arc::new("-0".to_string()),
                    Arc::new("7".to_string()),
                    Arc::new("-7".to_string()),
                    Arc::new("100".to_string()),
                    Arc::new("1000000".to_string()),
                    Arc::new("123456789".to_string()),
                    Arc::new("-123456789".to_string()),
                    Arc::new("999999999".to_string()),
                    Arc::new("-999999999".to_string()),
                    Arc::new("1000000000".to_string()),
                    Arc::new("-1000000000".to_string()),
                    Arc::new("1234567890".to_string()),
                    Arc::new("2147483647".to_string()),
                    Arc::new("2147483648".to_string()),
                    Arc::new("-2147483648".to_string()),
                    Arc::new("-2147483649".to_string()),
                    Arc::new("9223372036854775807".to_string()),
                    Arc::new("-9223372036854775807".to_string()),
                    Arc::new("9223372036854775808".to_string()),
                    Arc::new("-9223372036854775809".to_string()),
                    Arc::new("99999999999999999999".to_string()),
                    Arc::new("12345678901234567890123".to_string()),
                    Arc::new("[999999999,1000000000,-1234567890]".to_string()),
                    Arc::new("[12345678901234567890,2]".to_string()),
                    Arc::new("{\"n\":-2147483649}".to_string()),
                    Arc::new("1.8e308".to_string()),
                    Arc::new("1e999".to_string()),
                    Arc::new("-1e999".to_string()),
                    Arc::new("123456789 ".to_string()),
                    Arc::new("1234567890 ".to_string()),
                    Arc::new("[-0,0]".to_string()),
                ]);
                let length7 = temper_core::ListedTrait::len(&list6);
                let mut i7: i32 = 0;
                while i7 < length7 {
                    let s7 = temper_core::ListedTrait::get(&list6, i7);
                    i7 = i7.wrapping_add(1);
                    println!("`{s7}` -> {}", parse_outcome(s7.clone()));
                }
            }
            {
                let negative_zero =
                    (|| Ok::<_, temper_core::Error>(Some(temper_std::json::parse_json("-0")?)))()
                        .unwrap_or(None);
                let negative_zero_float = if negative_zero.is_some()
                    && temper_core::is::<temper_std::json::JsonInt32>(
                        negative_zero.clone().unwrap(),
                    )
                {
                    temper_core::float64::to_string(
                        temper_core::cast::<temper_std::json::JsonInt32>(
                            negative_zero.clone().unwrap(),
                        )
                        .unwrap()
                        .content() as f64,
                    )
                } else {
                    Arc::new("?".to_string())
                };
                println!("`-0` as Float64: {negative_zero_float}");
            }
            let float_cases: temper_core::List<Arc<String>> = Arc::new(vec![
                Arc::new("0.5".to_string()),
                Arc::new("-0.5".to_string()),
                Arc::new("0.0".to_string()),
                Arc::new("-0.0".to_string()),
                Arc::new("2147483647.0".to_string()),
                Arc::new("123456789012.5".to_string()),
                Arc::new("9223372036854775807.5".to_string()),
                Arc::new("0.0000001".to_string()),
                Arc::new("1.25e3".to_string()),
                Arc::new("1E-2".to_string()),
                Arc::new("1e+2".to_string()),
                Arc::new("1e5".to_string()),
                Arc::new("0e0".to_string()),
                Arc::new("0E+0".to_string()),
                Arc::new("-0e-0".to_string()),
                Arc::new("1e-400".to_string()),
                Arc::new("1.7976931348623157e308".to_string()),
                Arc::new("123456789e2".to_string()),
                Arc::new("-123456789.5".to_string()),
                Arc::new("1234567890e0".to_string()),
                Arc::new("-1234567890.5".to_string()),
            ]);
            let float_values: temper_core::List<f64> = Arc::new(vec![
                0.5,
                -0.5,
                0.0,
                -0.0,
                2147483647.0,
                123456789012.5,
                9.223372036854776e18,
                1e-7,
                1250.0,
                0.01,
                100.0,
                100000.0,
                0.0,
                0.0,
                -0.0,
                0.0,
                1.7976931348623157e308,
                12345678900.0,
                -123456789.5,
                1234567890.0,
                -1234567890.5,
            ]);
            {
                let mut k3: i32 = 0;
                while k3 < temper_core::ListedTrait::len(&float_cases) {
                    let s8 = temper_core::ListedTrait::get(&float_cases, k3);
                    let tree2 = (|| {
                        Ok::<_, temper_core::Error>(Some(temper_std::json::parse_json(s8.clone())?))
                    })()
                    .unwrap_or(None);
                    let ok = tree2.is_some() && temper_core::is::<temper_std::json::JsonFloat64>(
                        tree2.clone().unwrap(),
                    ) && temper_core::float64::to_string(
                        temper_core::cast::<temper_std::json::JsonFloat64>(tree2.clone().unwrap())
                            .unwrap()
                            .content(),
                    ) == temper_core::float64::to_string(temper_core::ListedTrait::get(
                        &float_values,
                        k3,
                    ));
                    println!(
                        "`{s8}` -> {}",
                        if ok {
                            Arc::new("f64 as expected".to_string())
                        } else {
                            parse_outcome(s8.clone())
                        }
                    );
                    k3 = k3.wrapping_add(1);
                }
            }
            {
                let list7: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("01".to_string()),
                    Arc::new("00".to_string()),
                    Arc::new("-01".to_string()),
                    Arc::new("007".to_string()),
                    Arc::new("0x10".to_string()),
                    Arc::new("-".to_string()),
                    Arc::new("- 1".to_string()),
                    Arc::new("--1".to_string()),
                    Arc::new("+1".to_string()),
                    Arc::new(".5".to_string()),
                    Arc::new("-.5".to_string()),
                    Arc::new("-a".to_string()),
                    Arc::new("1.".to_string()),
                    Arc::new("1.e5".to_string()),
                    Arc::new("1.5.2".to_string()),
                    Arc::new("1e".to_string()),
                    Arc::new("1E".to_string()),
                    Arc::new("1e+".to_string()),
                    Arc::new("1.0e-".to_string()),
                    Arc::new("0.5e+".to_string()),
                    Arc::new("1ee5".to_string()),
                    Arc::new("1e5e5".to_string()),
                    Arc::new("12a".to_string()),
                ]);
                let length8 = temper_core::ListedTrait::len(&list7);
                let mut i8: i32 = 0;
                while i8 < length8 {
                    let s9 = temper_core::ListedTrait::get(&list7, i8);
                    i8 = i8.wrapping_add(1);
                    println!("`{s9}` -> {}", parse_outcome(s9.clone()));
                }
            }
            {
                let list8: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("true".to_string()),
                    Arc::new("false".to_string()),
                    Arc::new("null".to_string()),
                    Arc::new("tru".to_string()),
                    Arc::new("nul".to_string()),
                    Arc::new("fals".to_string()),
                    Arc::new("nulll".to_string()),
                    Arc::new("falsey".to_string()),
                    Arc::new("True".to_string()),
                    Arc::new("NaN".to_string()),
                    Arc::new("Infinity".to_string()),
                    Arc::new("-Infinity".to_string()),
                    Arc::new("true false".to_string()),
                    Arc::new(String::new()),
                    Arc::new(" ".to_string()),
                    Arc::new("{}".to_string()),
                    Arc::new("[]".to_string()),
                    Arc::new(" { \"a\" : 1 , \"b\" : [ true , false , null ] } ".to_string()),
                    Arc::new("{\"a\":1,\"a\":2,\"b\":3,\"a\":4}".to_string()),
                    Arc::new("{\"k\":{\"k\":{\"k\":[]}},\"j\":{}}".to_string()),
                    Arc::new(
                        "[{\"id\":1,\"name\":\"x\"},{\"id\":2,\"name\":\"y\",\"tags\":[\"a\",\"b\"]}]"
                            .to_string(),
                    ),
                    Arc::new("{".to_string()),
                    Arc::new("{\"a\"".to_string()),
                    Arc::new("{\"a\":".to_string()),
                    Arc::new("{\"a\":1".to_string()),
                    Arc::new("{\"a\":1,".to_string()),
                    Arc::new("{\"a\" 1}".to_string()),
                    Arc::new("{\"a\":}".to_string()),
                    Arc::new("{\"a\":1,}".to_string()),
                    Arc::new("{\"a\":1 \"b\":2}".to_string()),
                    Arc::new("{,}".to_string()),
                    Arc::new("{1:2}".to_string()),
                    Arc::new("[".to_string()),
                    Arc::new("[1".to_string()),
                    Arc::new("[1,".to_string()),
                    Arc::new("[1,2".to_string()),
                    Arc::new("[1 2]".to_string()),
                    Arc::new("[\"a\" \"b\"]".to_string()),
                    Arc::new("[1]x".to_string()),
                ]);
                let length9 = temper_core::ListedTrait::len(&list8);
                let mut i9: i32 = 0;
                while i9 < length9 {
                    let s10 = temper_core::ListedTrait::get(&list8, i9);
                    i9 = i9.wrapping_add(1);
                    println!("`{s10}` -> {}", parse_outcome(s10.clone()));
                }
            }
            println!("spaces: {}", parse_outcome(" \t\n\r[\t1\n,\r2 ] \n"));
            Ok(())
        })
        .clone()
}

pub(crate) fn quote_json(s: impl ToArcString) -> Arc<String> {
    let s = s.to_arc_string();
    let p = temper_std::json::JsonTextProducer::new(None);
    p.string_value(s.clone());
    p.to_json_string()
        .unwrap_or_else(|_| Arc::new("?!".to_string()))
}

pub(crate) fn describe_json(t: temper_std::json::JsonSyntaxTree) -> Arc<String> {
    if temper_core::is::<temper_std::json::JsonObject>(t.clone()) {
        let parts: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
        temper_core::MappedTrait::for_each(
            &temper_core::cast::<temper_std::json::JsonObject>(t.clone())
                .unwrap()
                .properties(),
            &(|k: Arc<String>, vs: temper_core::List<temper_std::json::JsonSyntaxTree>| {
                temper_core::listed::add(
                    &parts,
                    Arc::new(format!(
                        "{}:[{}]",
                        quote_json(k.clone()),
                        temper_core::listed::join(
                            &vs,
                            Arc::new(",".to_string()),
                            &(|v: temper_std::json::JsonSyntaxTree| describe_json(v.clone())),
                        )
                    )),
                    None,
                );
            }),
        );
        Arc::new(format!(
            "{{{}}}",
            temper_core::listed::join(
                &parts,
                Arc::new(",".to_string()),
                &(|p: Arc<String>| p.clone()),
            )
        ))
    } else if temper_core::is::<temper_std::json::JsonArray>(t.clone()) {
        Arc::new(format!(
            "[{}]",
            temper_core::listed::join(
                &temper_core::cast::<temper_std::json::JsonArray>(t.clone())
                    .unwrap()
                    .elements(),
                Arc::new(",".to_string()),
                &(|v: temper_std::json::JsonSyntaxTree| describe_json(v.clone())),
            )
        ))
    } else if temper_core::is::<temper_std::json::JsonString>(t.clone()) {
        Arc::new(format!(
            "{}#{}",
            quote_json(
                temper_core::cast::<temper_std::json::JsonString>(t.clone())
                    .unwrap()
                    .content(),
            ),
            temper_core::string::count_between(
                temper_core::cast::<temper_std::json::JsonString>(t.clone())
                    .unwrap()
                    .content(),
                0usize,
                temper_core::cast::<temper_std::json::JsonString>(t.clone())
                    .unwrap()
                    .content()
                    .len(),
            )
        ))
    } else if temper_core::is::<temper_std::json::JsonInt32>(t.clone()) {
        Arc::new(format!(
            "i32 {}",
            temper_core::cast::<temper_std::json::JsonInt32>(t.clone())
                .unwrap()
                .content()
        ))
    } else if temper_core::is::<temper_std::json::JsonInt64>(t.clone()) {
        Arc::new(format!(
            "i64 {}",
            temper_core::cast::<temper_std::json::JsonInt64>(t.clone())
                .unwrap()
                .content()
        ))
    } else if temper_core::is::<temper_std::json::JsonFloat64>(t.clone()) {
        Arc::new(format!(
            "f64 {}",
            temper_core::float64::to_string(
                temper_core::cast::<temper_std::json::JsonFloat64>(t.clone())
                    .unwrap()
                    .content(),
            )
        ))
    } else if temper_core::is::<temper_std::json::JsonNumericToken>(t.clone()) {
        Arc::new(format!(
            "token {}",
            temper_core::cast::<temper_std::json::JsonNumericToken>(t.clone())
                .unwrap()
                .content()
        ))
    } else if temper_core::is::<temper_std::json::JsonBoolean>(t.clone()) {
        Arc::new(
            temper_core::cast::<temper_std::json::JsonBoolean>(t.clone())
                .unwrap()
                .content()
                .to_string(),
        )
    } else if temper_core::is::<temper_std::json::JsonNull>(t.clone()) {
        Arc::new("null".to_string())
    } else {
        Arc::new("?".to_string())
    }
}

pub(crate) fn parse_outcome(s: impl ToArcString) -> Arc<String> {
    let s = s.to_arc_string();
    let p = temper_std::json::JsonSyntaxTreeProducer::new();
    temper_std::json::parse_json_to_producer(
        s.clone(),
        temper_std::json::JsonProducer::new(p.clone()),
    );
    let error = p.json_error();
    if let Some(error) = &error {
        return Arc::new(format!("error: {error}"));
    }
    (|| Ok::<_, temper_core::Error>(describe_json(p.to_json_syntax_tree()?)))()
        .unwrap_or_else(|_| Arc::new("MISSING ERROR".to_string()))
}
