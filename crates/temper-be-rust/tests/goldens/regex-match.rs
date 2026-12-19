use std::convert::Infallible;
use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let regex = temper_std::regex::RegexNodeTrait::compiled(
                &temper_std::regex::Sequence::new(Arc::new(vec![
                    temper_std::regex::RegexNode::new(temper_std::regex::one_or_more(
                        temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                            Arc::new(vec![temper_std::regex::CodePart::new(
                                temper_std::regex::CodePoints::new("ab"),
                            )]),
                            None,
                        )),
                        None,
                    )),
                    temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("c")),
                ])),
            )
            .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
            let full = temper_std::regex::RegexNodeTrait::compiled(&temper_std::regex::entire(
                regex.data(),
            ))
            .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
            let strings: temper_core::List<Arc<String>> = Arc::new(vec![
                Arc::new("abc".to_string()),
                Arc::new("ac".to_string()),
                Arc::new("bbabac".to_string()),
                Arc::new("ab".to_string()),
                Arc::new("dc".to_string()),
                Arc::new("acc".to_string()),
                Arc::new("cbc".to_string()),
            ]);
            {
                let length = temper_core::ListedTrait::len(&strings);
                let mut i: i32 = 0;
                while i < length {
                    let string = temper_core::ListedTrait::get(&strings, i);
                    i = i.wrapping_add(1);
                    println!("found {string}: {}", regex.found(string.clone()));
                    println!("matches {string}: {}", full.found(string.clone()));
                }
            }
            let catcher = temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                temper_std::regex::Sequence::new(Arc::new(vec![
                    temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("a")),
                        1,
                        None,
                        Some(false),
                    )),
                    temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                        "intro",
                        temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "b",
                            )),
                            1,
                            None,
                            Some(false),
                        )),
                    )),
                    temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("c")),
                    temper_std::regex::RegexNode::new(temper_std::regex::Or::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "option1",
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "d",
                            )),
                        )),
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "alphaOption2",
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "e",
                            )),
                        )),
                    ]))),
                ])),
            ));
            TEXT.set(Arc::new("🌍aaabbceef".to_string()))
                .unwrap_or_else(|_| panic!());
            let r#match = {
                let subject = catcher.find(text(), None);
                subject.clone().unwrap_or_else(|| panic!())
            };
            check_group(r#match.full());
            check_group(temper_core::MappedTrait::get(
                &r#match.groups(),
                Arc::new("intro".to_string()),
            )?);
            check_group(temper_core::MappedTrait::get(
                &r#match.groups(),
                Arc::new("alphaOption2".to_string()),
            )?);
            let thing = temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                temper_std::regex::Repeat::new(
                    temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                        Arc::new(vec![temper_std::regex::CodePart::new(
                            temper_std::regex::CodeRange::new(97, 122),
                        )]),
                        Some(false),
                    )),
                    1,
                    None,
                    Some(false),
                ),
            ));
            let multi_text = Arc::new("---abc---xyz---".to_string());
            let first = {
                let subject2 = thing.find(multi_text.clone(), None);
                subject2.clone().unwrap_or_else(|| panic!())
            };
            let second = {
                let subject3 = thing.find(multi_text.clone(), Some(first.full().end()));
                subject3.clone().unwrap_or_else(|| panic!())
            };
            println!(
                "Found both {} and {}.",
                first.full().value(),
                second.full().value()
            );
            MORE_TEXT
                .set(Arc::new("🌍aaabbcee🌎abcd🌏".to_string()))
                .unwrap_or_else(|_| panic!());
            let replaced = temper_core::into_ok(
                catcher.replace::<Infallible>(
                    more_text(),
                    Arc::new(move |r#match: temper_std::regex::Match| {
                        let groups: temper_core::Map<Arc<String>, temper_std::regex::Group> =
                            r#match.groups();
                        let option1 = (|| {
                            Ok::<_, temper_core::MissingKey>(
                                temper_core::MappedTrait::get(
                                    &groups,
                                    Arc::new("option1".to_string()),
                                )?
                                .value(),
                            )
                        })()
                        .unwrap_or_else(|_| Arc::new(String::new()));
                        let alpha_option2 = (|| {
                            Ok::<_, temper_core::MissingKey>(
                                temper_core::MappedTrait::get(
                                    &groups,
                                    Arc::new("alphaOption2".to_string()),
                                )?
                                .value(),
                            )
                        })()
                        .unwrap_or_else(|_| Arc::new(String::new()));
                        let begin = temper_core::string::count_between(
                            more_text(),
                            0usize,
                            r#match.full().begin(),
                        );
                        Ok(Arc::new(format!("-{option1}{alpha_option2}{begin}-")))
                    }),
                ),
            );
            println!("replaced: {replaced}");
            let not_replaced = temper_core::into_ok(
                catcher.replace::<Infallible>(
                    "nope",
                    Arc::new(move |_match: temper_std::regex::Match| {
                        Ok(Arc::new("hi".to_string()))
                    }),
                ),
            );
            println!("not replaced: {not_replaced}");
            let no_match = {
                let subject4 = {
                    let subject5 = {
                        let subject6 = catcher.find("not here", None);
                        subject6.as_ref().map(|subject6| subject6.full())
                    };
                    subject5.as_ref().map(|subject5| subject5.value())
                };
                subject4
                    .clone()
                    .unwrap_or_else(|| Arc::new("sorry".to_string()))
            };
            println!("No match says {no_match}");
            let or = temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                temper_std::regex::Or::new(Arc::new(vec![
                    temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("ab")),
                    temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("bc")),
                ])),
            ))
            .data();
            let option1 = Arc::new("ab".to_string());
            let option2 = Arc::new("bc".to_string());
            let option_none = Arc::new("cb".to_string());
            println!(
                "or option 1: {}",
                temper_std::regex::RegexNodeTrait::found(&or, option1.clone())
                    .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"))
            );
            println!(
                "or option 2: {}",
                temper_std::regex::RegexNodeTrait::found(&or, option2.clone())
                    .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"))
            );
            println!(
                "or option none: {}",
                temper_std::regex::RegexNodeTrait::found(&or, option_none.clone())
                    .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"))
            );
            let begin2 = temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                temper_std::regex::Sequence::new(Arc::new(vec![
                    temper_std::regex::RegexNode::new(temper_std::regex::begin()),
                    temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("a")),
                ])),
            ));
            let begins_with_a_true = Arc::new("ab".to_string());
            let begins_with_a_false = Arc::new("bab".to_string());
            println!("begin true: {}", begin2.found(begins_with_a_true.clone()));
            println!("begin false: {}", begin2.found(begins_with_a_false.clone()));
            let negated_basic =
                temper_std::regex::RegexNodeTrait::compiled(&temper_std::regex::entire(
                    temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                        temper_std::regex::Sequence::new(Arc::new(vec![
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "a",
                            )),
                            temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                                Arc::new(vec![temper_std::regex::CodePart::new(
                                    temper_std::regex::CodeRange::new(97, 99),
                                )]),
                                Some(true),
                            )),
                        ])),
                    ))
                    .data(),
                ))
                .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
            let nb_true = Arc::new("a🌍".to_string());
            let nb_false = Arc::new("ac".to_string());
            println!(
                "negated basic true: {}",
                negated_basic.found(nb_true.clone())
            );
            println!(
                "negated basic false: {}",
                negated_basic.found(nb_false.clone())
            );
            let simpler_lines =
                Arc::new("It was the best of times.\nIt was the worst of times.".to_string());
            println!("{}", {
                let subject7 = {
                    let subject8 = {
                        let subject9 = temper_std::regex::Regex::new(
                            temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                                temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                                    Arc::new(vec![]),
                                    Some(true),
                                )),
                                1,
                                None,
                                Some(false),
                            )),
                        )
                        .find(simpler_lines.clone(), None);
                        subject9.as_ref().map(|subject9| subject9.full())
                    };
                    subject8.as_ref().map(|subject8| subject8.value())
                };
                subject7
                    .clone()
                    .unwrap_or_else(|| Arc::new("-".to_string()))
            });
            println!("{}", {
                let subject10 = {
                    let subject11 = {
                        let subject12 = temper_std::regex::Regex::new(
                            temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                                temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                                    Arc::new(vec![]),
                                    Some(false),
                                )),
                                1,
                                None,
                                Some(false),
                            )),
                        )
                        .find(simpler_lines.clone(), None);
                        subject12.as_ref().map(|subject12| subject12.full())
                    };
                    subject11.as_ref().map(|subject11| subject11.value())
                };
                subject10
                    .clone()
                    .unwrap_or_else(|| Arc::new("-".to_string()))
            });
            let any_code = temper_std::regex::CodeSet::new(Arc::new(vec![]), Some(true));
            let one_code = temper_std::regex::RegexNodeTrait::compiled(&temper_std::regex::entire(
                temper_std::regex::RegexNode::new(any_code.clone()),
            ))
            .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
            let two_codes = temper_std::regex::RegexNodeTrait::compiled(&temper_std::regex::entire(
                temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                    temper_std::regex::RegexNode::new(any_code.clone()),
                    2,
                    Some(2),
                    None,
                )),
            ))
            .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
            let two_basic = temper_std::regex::RegexNodeTrait::compiled(&temper_std::regex::entire(
                temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                    temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                        Arc::new(vec![temper_std::regex::CodePart::new(
                            temper_std::regex::CodeRange::new(0, 65535),
                        )]),
                        None,
                    )),
                    2,
                    Some(2),
                    None,
                )),
            ))
            .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
            println!(
                "any: {} {} {} {}",
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::begin()),
                        temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                            Arc::new(vec![]),
                            Some(true),
                        )),
                        temper_std::regex::RegexNode::new(temper_std::regex::end()),
                    ])),
                ))
                .found("🌍"),
                one_code.found("🌍"),
                two_codes.found("🌍"),
                two_codes.found("a🌍")
            );
            println!(
                "halves: {} {} {}",
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::begin()),
                        temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                            temper_std::regex::RegexNode::new(temper_std::regex::dot()),
                            2,
                            Some(2),
                            Some(false),
                        )),
                        temper_std::regex::RegexNode::new(temper_std::regex::end()),
                    ])),
                ))
                .found("🌍"),
                two_basic.found("🌍"),
                two_basic.found("ab")
            );
            let not_low =
                temper_std::regex::RegexNodeTrait::compiled(&temper_std::regex::one_or_more(
                    temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                        Arc::new(vec![temper_std::regex::CodePart::new(
                            temper_std::regex::CodeRange::new(0, 47),
                        )]),
                        Some(true),
                    )),
                    None,
                ))
                .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
            println!("not low: {}", {
                let subject13 = {
                    let subject14 = {
                        let subject15 = not_low.find("-/a🌍-", None);
                        subject15.as_ref().map(|subject15| subject15.full())
                    };
                    subject14.as_ref().map(|subject14| subject14.value())
                };
                subject13
                    .clone()
                    .unwrap_or_else(|| Arc::new("-".to_string()))
            });
            println!("not space or >: {}", {
                let subject16 = {
                    let subject17 = {
                        let subject18 = temper_std::regex::Regex::new(
                            temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                                temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                                    Arc::new(vec![
                                        temper_std::regex::CodePart::new(
                                            temper_std::regex::CodePoints::new("\t"),
                                        ),
                                        temper_std::regex::CodePart::new(
                                            temper_std::regex::CodePoints::new("\n"),
                                        ),
                                        temper_std::regex::CodePart::new(
                                            temper_std::regex::CodePoints::new(" "),
                                        ),
                                        temper_std::regex::CodePart::new(
                                            temper_std::regex::CodePoints::new(">"),
                                        ),
                                    ]),
                                    Some(true),
                                )),
                                1,
                                None,
                                Some(false),
                            )),
                        )
                        .find("ab>c", None);
                        subject18.as_ref().map(|subject18| subject18.full())
                    };
                    subject17.as_ref().map(|subject17| subject17.value())
                };
                subject16
                    .clone()
                    .unwrap_or_else(|| Arc::new("-".to_string()))
            });
            let id_start = temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                temper_std::regex::CodeSet::new(
                    Arc::new(vec![
                        temper_std::regex::CodePart::new(temper_std::regex::CodeRange::new(
                            97,
                            122,
                        )),
                        temper_std::regex::CodePart::new(temper_std::regex::CodeRange::new(65, 90)),
                        temper_std::regex::CodePart::new(temper_std::regex::CodePoints::new("_")),
                    ]),
                    Some(false),
                ),
            ))
            .data();
            let id_continue = temper_std::regex::Or::new(Arc::new(vec![
                id_start.clone(),
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::CodeSet::new(
                        Arc::new(vec![temper_std::regex::CodePart::new(
                            temper_std::regex::CodeRange::new(48, 57),
                        )]),
                        Some(false),
                    ),
                ))
                .data(),
            ]));
            let word2 = temper_std::regex::RegexNodeTrait::compiled(
                &temper_std::regex::Sequence::new(Arc::new(vec![
                    temper_std::regex::RegexNode::new(temper_std::regex::word_boundary()),
                    id_start.clone(),
                    temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(id_continue.clone()),
                        0,
                        None,
                        None,
                    )),
                    temper_std::regex::RegexNode::new(temper_std::regex::word_boundary()),
                ])),
            )
            .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
            let expected = Arc::new("def_456".to_string());
            let found = {
                let subject19 = {
                    let subject20 = {
                        let subject21 =
                            word2.find(Arc::new(format!("123_abc {expected} ghi_789")), None);
                        subject21.as_ref().map(|subject21| subject21.full())
                    };
                    subject20.as_ref().map(|subject20| subject20.value())
                };
                subject19
                    .clone()
                    .unwrap_or_else(|| Arc::new("-".to_string()))
            };
            println!("Found id: {found}");
            let string_to_escape = Arc::new("$(*^".to_string());
            let regex_with_interpolated_string =
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::dot()),
                        temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                string_to_escape.clone(),
                            )),
                            1,
                            None,
                            Some(false),
                        )),
                        temper_std::regex::RegexNode::new(temper_std::regex::dot()),
                    ])),
                ));
            let string_to_escape_and_more =
                Arc::new(format!("a{string_to_escape}{string_to_escape}b"));
            let escaped_match = {
                let subject22 =
                    regex_with_interpolated_string.find(string_to_escape_and_more.clone(), None);
                subject22.clone().unwrap_or_else(|| panic!())
            };
            println!("{}", escaped_match.full().value());
            let own_full_match = {
                let subject23 = temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::dot()),
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "full",
                            temper_std::regex::RegexNode::new(temper_std::regex::dot()),
                        )),
                    ])),
                ))
                .find("ab", None);
                subject23.clone().unwrap_or_else(|| panic!())
            };
            let own_full = temper_core::MappedTrait::get(
                &own_full_match.groups(),
                Arc::new("full".to_string()),
            )?
            .value();
            println!("Own full: {own_full} vs {}", own_full_match.full().value());
            let combo_lines =
                Arc::new("It was the best\nof times.\r\n\rIt was the worst of times.".to_string());
            {
                let list: temper_core::List<Arc<String>> = temper_std::regex::Regex::new(
                    temper_std::regex::RegexNode::new(temper_std::regex::Or::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("\n")),
                        temper_std::regex::RegexNode::new(temper_std::regex::Sequence::new(
                            Arc::new(vec![
                                temper_std::regex::RegexNode::new(
                                    temper_std::regex::CodePoints::new("\r"),
                                ),
                                temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::CodePoints::new("\n"),
                                    ),
                                    0,
                                    Some(1),
                                    Some(false),
                                )),
                            ]),
                        )),
                    ]))),
                )
                .split(combo_lines.clone());
                let length2 = temper_core::ListedTrait::len(&list);
                let mut i2: i32 = 0;
                while i2 < length2 {
                    let line = temper_core::ListedTrait::get(&list, i2);
                    i2 = i2.wrapping_add(1);
                    println!("{line};");
                }
            }
            ABC.set(Arc::new("abcbc".to_string()))
                .unwrap_or_else(|_| panic!());
            let after_a = temper_core::string::next(abc(), 0usize);
            let caret = {
                let subject24 = {
                    let subject25 = {
                        let subject26 =
                            temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                                temper_std::regex::Sequence::new(Arc::new(vec![
                                    temper_std::regex::RegexNode::new(temper_std::regex::begin()),
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::CodePoints::new("b"),
                                    ),
                                ])),
                            ))
                            .find(abc(), Some(after_a));
                        subject26.as_ref().map(|subject26| subject26.full())
                    };
                    subject25.as_ref().map(|subject25| subject25.value())
                };
                subject24
                    .clone()
                    .unwrap_or_else(|| Arc::new("-".to_string()))
            };
            let edge = {
                let subject27 = {
                    let subject28 = {
                        let subject29 =
                            temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                                temper_std::regex::Sequence::new(Arc::new(vec![
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::word_boundary(),
                                    ),
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::CodePoints::new("b"),
                                    ),
                                ])),
                            ))
                            .find(abc(), Some(after_a));
                        subject29.as_ref().map(|subject29| subject29.full())
                    };
                    subject28.as_ref().map(|subject28| subject28.value())
                };
                subject27
                    .clone()
                    .unwrap_or_else(|| Arc::new("-".to_string()))
            };
            let later = {
                let subject30 = temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("b")),
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "c",
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "c",
                            )),
                        )),
                    ])),
                ))
                .find(abc(), Some(temper_core::string::next(abc(), after_a)));
                subject30.clone().unwrap_or_else(|| panic!())
            };
            let later_c =
                temper_core::MappedTrait::get(&later.groups(), Arc::new("c".to_string()))?;
            println!("from 1: ^b {caret}, \\bb {edge}");
            println!(
                "from 2: full at {}, c at {}",
                at(later.full().begin()),
                at(later_c.begin())
            );
            let top_basic =
                temper_std::regex::RegexNodeTrait::compiled(&temper_std::regex::CodeSet::new(
                    Arc::new(vec![temper_std::regex::CodePart::new(
                        temper_std::regex::CodeRange::new(65520, 65535),
                    )]),
                    None,
                ))
                .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
            let ffff = temper_std::regex::RegexNodeTrait::found(
                &temper_std::regex::CodePoints::new("￿"),
                Arc::new("￿".to_string()),
            )
            .unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
            println!("U+FFFF: {} {ffff}", top_basic.found("x￿"));
            let named = {
                let subject31 = temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "a",
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "x",
                            )),
                        )),
                        temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                            temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                                "b",
                                temper_std::regex::RegexNode::new(
                                    temper_std::regex::CodePoints::new("y"),
                                ),
                            )),
                            0,
                            Some(1),
                            Some(false),
                        )),
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "c",
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "z",
                            )),
                        )),
                    ])),
                ))
                .find("xz", None);
                subject31.clone().unwrap_or_else(|| panic!())
            };
            println!(
                "groups: {}",
                temper_core::listed::join(
                    &*temper_core::MappedTrait::keys(&named.groups()),
                    Arc::new(",".to_string()),
                    &(|it: Arc<String>| it.clone()),
                )
            );
            show_split(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Capture::new(
                        "d",
                        temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                            Arc::new(vec![temper_std::regex::CodePart::new(
                                temper_std::regex::CodeRange::new(48, 57),
                            )]),
                            Some(false),
                        )),
                    ),
                )),
                "a1b2c",
            );
            show_split(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Or::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "x",
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "-",
                            )),
                        )),
                        temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(",")),
                    ])),
                )),
                "a-b,c",
            );
            show_split(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("x")),
                        0,
                        None,
                        Some(false),
                    ),
                )),
                "axb",
            );
            show_split(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::CodePoints::new(","),
                )),
                ",a,b,",
            );
            show_split(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::CodePoints::new(","),
                )),
                "",
            );
            show_split(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("x")),
                        0,
                        None,
                        Some(false),
                    ),
                )),
                "",
            );
            println!(
                "replaced: [{}]",
                temper_core::into_ok(
                    temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                        temper_std::regex::CodePoints::new("a"),
                    ))
                    .replace::<Infallible>(
                        "ab",
                        Arc::new(move |_m: temper_std::regex::Match| Ok(Arc::new(String::new()))),
                    ),
                )
            );
            let dot_text = Arc::new("a\rb c\u{85}d🌍".to_string());
            let dots: temper_core::List<Arc<String>> = temper_std::regex::Regex::new(
                temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                    temper_std::regex::RegexNode::new(temper_std::regex::dot()),
                    1,
                    None,
                    Some(false),
                )),
            )
            .split(dot_text.clone());
            println!(
                "dot: {} {} {} {}",
                temper_core::ListedTrait::len(&dots),
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::begin()),
                        temper_std::regex::RegexNode::new(temper_std::regex::dot()),
                        temper_std::regex::RegexNode::new(temper_std::regex::end()),
                    ])),
                ))
                .found("🌍"),
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::begin()),
                        temper_std::regex::RegexNode::new(temper_std::regex::dot()),
                        temper_std::regex::RegexNode::new(temper_std::regex::end()),
                    ])),
                ))
                .found("\u{85}"),
                {
                    let subject32 = {
                        let subject33 = {
                            let subject34 = temper_std::regex::Regex::new(
                                temper_std::regex::RegexNode::new(temper_std::regex::dot()),
                            )
                            .find("🌍", None);
                            subject34.as_ref().map(|subject34| subject34.full())
                        };
                        subject33.as_ref().map(|subject33| subject33.value())
                    };
                    subject32
                        .clone()
                        .unwrap_or_else(|| Arc::new("-".to_string()))
                }
            );
            println!(
                "end: {} {}",
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("a")),
                        temper_std::regex::RegexNode::new(temper_std::regex::end()),
                    ])),
                ))
                .found("a\n"),
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("a")),
                        temper_std::regex::RegexNode::new(temper_std::regex::end()),
                    ])),
                ))
                .found("a")
            );
            println!(
                "digit: {} {}",
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::digit(),
                ))
                .found("٣"),
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::CodeSet::new(
                        Arc::new(vec![temper_std::regex::CodePart::new(
                            temper_std::regex::digit(),
                        )]),
                        Some(false),
                    ),
                ))
                .found("٣")
            );
            println!(
                "word: {} {}",
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::word(),
                ))
                .found("é"),
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::CodeSet::new(
                        Arc::new(vec![temper_std::regex::CodePart::new(
                            temper_std::regex::word(),
                        )]),
                        Some(true),
                    ),
                ))
                .found("é")
            );
            println!(
                "boundary: {} {}",
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("a")),
                        temper_std::regex::RegexNode::new(temper_std::regex::word_boundary()),
                    ])),
                ))
                .found("aπ"),
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::word_boundary()),
                        temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new("π")),
                    ])),
                ))
                .found("π")
            );
            let spaces = Arc::new("\t\n\u{b}\u{c}\r         　\u{feff}".to_string());
            println!(
                "space: {} {} {}",
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::begin()),
                        temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                            temper_std::regex::RegexNode::new(temper_std::regex::space()),
                            1,
                            None,
                            Some(false),
                        )),
                        temper_std::regex::RegexNode::new(temper_std::regex::end()),
                    ])),
                ))
                .found(spaces.clone()),
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Sequence::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::begin()),
                        temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                            temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                                Arc::new(vec![temper_std::regex::CodePart::new(
                                    temper_std::regex::space(),
                                )]),
                                Some(false),
                            )),
                            1,
                            None,
                            Some(false),
                        )),
                        temper_std::regex::RegexNode::new(temper_std::regex::end()),
                    ])),
                ))
                .found(spaces.clone()),
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::CodeSet::new(
                        Arc::new(vec![temper_std::regex::CodePart::new(
                            temper_std::regex::space(),
                        )]),
                        Some(true),
                    ),
                ))
                .found(" ")
            );
            println!(
                "not space: {} {}",
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::space(),
                ))
                .found("\u{e}\u{85}᠎\u{200b}"),
                {
                    let subject35 = {
                        let subject36 = {
                            let subject37 = temper_std::regex::Regex::new(
                                temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::CodeSet::new(
                                            Arc::new(vec![temper_std::regex::CodePart::new(
                                                temper_std::regex::space(),
                                            )]),
                                            Some(true),
                                        ),
                                    ),
                                    1,
                                    None,
                                    Some(false),
                                )),
                            )
                            .find(" x　", None);
                            subject37.as_ref().map(|subject37| subject37.full())
                        };
                        subject36.as_ref().map(|subject36| subject36.value())
                    };
                    subject35
                        .clone()
                        .unwrap_or_else(|| Arc::new("-".to_string()))
                }
            );
            show_captures(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "a",
                            temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                                temper_std::regex::RegexNode::new(
                                    temper_std::regex::CodePoints::new("a"),
                                ),
                                1,
                                None,
                                Some(false),
                            )),
                        )),
                        0,
                        None,
                        Some(false),
                    ),
                )),
                "aab",
            );
            show_captures(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "a",
                            )),
                            0,
                            Some(1),
                            Some(false),
                        )),
                        0,
                        None,
                        Some(false),
                    ),
                )),
                "aab",
            );
            show_captures(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "a",
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "ab",
                            )),
                        )),
                        1,
                        None,
                        Some(false),
                    ),
                )),
                "ababx",
            );
            show_captures(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::Sequence::new(
                            Arc::new(vec![
                                temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                                    "a",
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::CodePoints::new("a"),
                                    ),
                                )),
                                temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                                    "b",
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::CodePoints::new("b"),
                                    ),
                                )),
                            ]),
                        )),
                        1,
                        None,
                        Some(false),
                    ),
                )),
                "abab",
            );
            show_captures(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "a",
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "a",
                            )),
                        )),
                        0,
                        Some(1),
                        Some(false),
                    ),
                )),
                "b",
            );
            show_captures(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "a",
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "a",
                            )),
                        )),
                        0,
                        Some(1),
                        Some(false),
                    ),
                )),
                "a",
            );
            show_captures(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::Sequence::new(
                            Arc::new(vec![
                                temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                                    "key",
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::Repeat::new(
                                            temper_std::regex::RegexNode::new(
                                                temper_std::regex::CodeSet::new(
                                                    Arc::new(vec![
                                                        temper_std::regex::CodePart::new(
                                                            temper_std::regex::CodeRange::new(
                                                                97,
                                                                122,
                                                            ),
                                                        ),
                                                    ]),
                                                    Some(false),
                                                ),
                                            ),
                                            1,
                                            None,
                                            Some(false),
                                        ),
                                    ),
                                )),
                                temper_std::regex::RegexNode::new(
                                    temper_std::regex::CodePoints::new("="),
                                ),
                                temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                                    "value",
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::Repeat::new(
                                            temper_std::regex::RegexNode::new(
                                                temper_std::regex::CodeSet::new(
                                                    Arc::new(vec![
                                                        temper_std::regex::CodePart::new(
                                                            temper_std::regex::CodeRange::new(
                                                                48,
                                                                57,
                                                            ),
                                                        ),
                                                    ]),
                                                    Some(false),
                                                ),
                                            ),
                                            1,
                                            None,
                                            Some(false),
                                        ),
                                    ),
                                )),
                                temper_std::regex::RegexNode::new(
                                    temper_std::regex::CodePoints::new(";"),
                                ),
                            ]),
                        )),
                        0,
                        None,
                        Some(false),
                    ),
                )),
                "x=1;yy=22;",
            );
            show_captures(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::Sequence::new(
                            Arc::new(vec![
                                temper_std::regex::RegexNode::new(temper_std::regex::Repeat::new(
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::Capture::new(
                                            "a",
                                            temper_std::regex::RegexNode::new(
                                                temper_std::regex::CodePoints::new("a"),
                                            ),
                                        ),
                                    ),
                                    1,
                                    None,
                                    Some(false),
                                )),
                                temper_std::regex::RegexNode::new(
                                    temper_std::regex::CodePoints::new("c"),
                                ),
                            ]),
                        )),
                        1,
                        None,
                        Some(false),
                    ),
                )),
                "aacac",
            );
            show_captures(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "outer",
                            temper_std::regex::RegexNode::new(temper_std::regex::Sequence::new(
                                Arc::new(vec![
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::Repeat::new(
                                            temper_std::regex::RegexNode::new(
                                                temper_std::regex::Capture::new(
                                                    "inner",
                                                    temper_std::regex::RegexNode::new(
                                                        temper_std::regex::CodeSet::new(
                                                            Arc::new(vec![
                                                                temper_std::regex::CodePart::new(
                                                                    temper_std::regex::CodeRange::new(
                                                                        48,
                                                                        57,
                                                                    ),
                                                                ),
                                                            ]),
                                                            Some(false),
                                                        ),
                                                    ),
                                                ),
                                            ),
                                            1,
                                            None,
                                            Some(false),
                                        ),
                                    ),
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::CodePoints::new(","),
                                    ),
                                ]),
                            )),
                        )),
                        1,
                        None,
                        Some(false),
                    ),
                )),
                "1,23,",
            );
            show_split(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::Repeat::new(
                        temper_std::regex::RegexNode::new(temper_std::regex::Sequence::new(
                            Arc::new(vec![
                                temper_std::regex::RegexNode::new(
                                    temper_std::regex::CodePoints::new("-"),
                                ),
                                temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                                    "d",
                                    temper_std::regex::RegexNode::new(
                                        temper_std::regex::CodeSet::new(
                                            Arc::new(vec![temper_std::regex::CodePart::new(
                                                temper_std::regex::CodeRange::new(48, 57),
                                            )]),
                                            Some(false),
                                        ),
                                    ),
                                )),
                            ]),
                        )),
                        1,
                        None,
                        Some(false),
                    ),
                )),
                "a-1-2b-3c",
            );
            let a = temper_std::regex::CodePoints::new("a");
            let b = temper_std::regex::CodePoints::new("b");
            let rejected: temper_core::List<temper_std::regex::Repeat> = Arc::new(vec![
                temper_std::regex::Repeat::new(
                    temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                        "a",
                        temper_std::regex::RegexNode::new(temper_std::regex::optional(
                            temper_std::regex::RegexNode::new(a.clone()),
                            None,
                        )),
                    )),
                    0,
                    None,
                    None,
                ),
                temper_std::regex::one_or_more(
                    temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                        "a",
                        temper_std::regex::RegexNode::new(temper_std::regex::Or::new(Arc::new(
                            vec![
                                temper_std::regex::RegexNode::new(a.clone()),
                                temper_std::regex::RegexNode::new(temper_std::regex::optional(
                                    temper_std::regex::RegexNode::new(b.clone()),
                                    None,
                                )),
                            ],
                        ))),
                    )),
                    None,
                ),
                temper_std::regex::one_or_more(
                    temper_std::regex::RegexNode::new(temper_std::regex::Or::new(Arc::new(vec![
                        temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                            "a",
                            temper_std::regex::RegexNode::new(a.clone()),
                        )),
                        temper_std::regex::RegexNode::new(b.clone()),
                    ]))),
                    None,
                ),
                temper_std::regex::one_or_more(
                    temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                        "a",
                        temper_std::regex::RegexNode::new(temper_std::regex::Or::new(Arc::new(
                            vec![
                                temper_std::regex::RegexNode::new(a.clone()),
                                temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                                    "b",
                                    temper_std::regex::RegexNode::new(b.clone()),
                                )),
                            ],
                        ))),
                    )),
                    None,
                ),
                temper_std::regex::one_or_more(
                    temper_std::regex::RegexNode::new(temper_std::regex::Sequence::new(Arc::new(
                        vec![
                            temper_std::regex::RegexNode::new(temper_std::regex::CodePoints::new(
                                "x",
                            )),
                            temper_std::regex::RegexNode::new(temper_std::regex::optional(
                                temper_std::regex::RegexNode::new(temper_std::regex::Capture::new(
                                    "a",
                                    temper_std::regex::RegexNode::new(a.clone()),
                                )),
                                None,
                            )),
                        ],
                    ))),
                    None,
                ),
            ]);
            {
                let length3 = temper_core::ListedTrait::len(&rejected);
                let mut i3: i32 = 0;
                while i3 < length3 {
                    let node = temper_core::ListedTrait::get(&rejected, i3);
                    i3 = i3.wrapping_add(1);
                    let problem = (|| {
                        temper_std::regex::RegexNodeTrait::compiled(&node)?;
                        Ok::<_, temper_std::regex::RegexError>(Arc::new("compiled".to_string()))
                    })()
                    .unwrap_or_else(|e| {
                        if temper_core::is::<temper_std::regex::RegexCaptureError>(e.clone()) {
                            temper_core::cast::<temper_std::regex::RegexCaptureError>(e.clone())
                                .unwrap()
                                .problem()
                        } else {
                            Arc::new("other".to_string())
                        }
                    });
                    println!("rejected: {problem}");
                }
            }
            Ok(())
        })
        .clone()
}

static TEXT: OnceLock<Arc<String>> = OnceLock::new();

pub(crate) fn text() -> Arc<String> {
    crate::support::initialized(|| TEXT.get()).clone()
}

pub(crate) fn check_group(group: temper_std::regex::Group) {
    let name = group.name();
    let value = group.value();
    let begin = group.begin();
    let end = group.end();
    let size = Arc::new(temper_core::string::count_between(text(), begin, end).to_string());
    let begin = Arc::new(temper_core::string::count_between(text(), 0usize, begin).to_string());
    println!("match group '{name}': '{value}' at {begin} size {size}");
}

static MORE_TEXT: OnceLock<Arc<String>> = OnceLock::new();

pub(crate) fn more_text() -> Arc<String> {
    crate::support::initialized(|| MORE_TEXT.get()).clone()
}

static ABC: OnceLock<Arc<String>> = OnceLock::new();

pub(crate) fn abc() -> Arc<String> {
    crate::support::initialized(|| ABC.get()).clone()
}

pub(crate) fn at(index: usize) -> Arc<String> {
    Arc::new(temper_core::string::count_between(abc(), 0usize, index).to_string())
}

pub(crate) fn show_split(regex: temper_std::regex::Regex, text: impl ToArcString) {
    let text = text.to_arc_string();
    let parts: temper_core::List<Arc<String>> = regex.split(text.clone());
    println!(
        "split {text}: {} [{}]",
        temper_core::ListedTrait::len(&parts),
        temper_core::listed::join(
            &parts,
            Arc::new("|".to_string()),
            &(|it: Arc<String>| it.clone()),
        )
    );
}

pub(crate) fn show_captures(regex: temper_std::regex::Regex, text: impl ToArcString) {
    let text = text.to_arc_string();
    let m = {
        let subject = regex.find(text.clone(), None);
        subject.clone().unwrap_or_else(|| panic!())
    };
    let line: Arc<RwLock<Arc<String>>> =
        Arc::new(RwLock::new(Arc::new(format!("[{}]", m.full().value()))));
    temper_core::mapped::for_each(
        &m.groups(),
        &(|name: Arc<String>, group: temper_std::regex::Group| {
            let at = temper_core::string::count_between(&text, 0usize, group.begin());
            *line.write().unwrap() = Arc::new(format!(
                "{} {name}={}@{at}",
                temper_core::read_locked(&line),
                group.value()
            ));
        }),
    );
    println!("{}", temper_core::read_locked(&line));
}
