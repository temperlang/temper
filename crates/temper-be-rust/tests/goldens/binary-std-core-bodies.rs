use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            {
                let mut n: i32 = 0;
                while n <= 6 {
                    let bytes =
                        temper_core::bytes::slice(&temper_core::bytes::to_utf8("foobar"), 0, n);
                    let base64 = temper_std::binary::to_base64(bytes.clone());
                    let back = temper_std::binary::from_base64(base64.clone())
                        .unwrap_or_else(|_| bytes_of(Arc::new(vec![238])));
                    let digits = temper_std::binary::to_hex(bytes.clone());
                    let again = temper_std::binary::from_hex(digits.clone())
                        .unwrap_or_else(|_| bytes_of(Arc::new(vec![238])));
                    println!(
                        "[{base64}] [{digits}] {} {}",
                        back.clone() == bytes.clone(),
                        again.clone() == bytes.clone()
                    );
                    n = n.wrapping_add(1);
                }
            }
            let foobar = temper_core::bytes::to_utf8("foobar");
            let upper = temper_std::binary::from_hex("666F6F626172")
                .unwrap_or_else(|_| bytes_of(Arc::new(vec![])));
            println!("{}", upper.clone() == foobar.clone());
            {
                let list: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("Zm9v YmFy".to_string()),
                    Arc::new("Zg=".to_string()),
                    Arc::new("Zg===".to_string()),
                    Arc::new("Zm9vYg==Zg==".to_string()),
                    Arc::new("Zh==".to_string()),
                    Arc::new("Zm8_".to_string()),
                    Arc::new("Z".to_string()),
                ]);
                let length = temper_core::ListedTrait::len(&list);
                let mut i3: i32 = 0;
                while i3 < length {
                    let text = temper_core::ListedTrait::get(&list, i3);
                    i3 = i3.wrapping_add(1);
                    println!(
                        "{text}: {}",
                        temper_core::bytes::len(
                            &temper_std::binary::from_base64(text.clone())
                                .unwrap_or_else(|_| bytes_of(Arc::new(vec![]))),
                        )
                    );
                }
            }
            let ff = bytes_of(Arc::new(vec![255, 254]));
            let url_decoded = temper_std::binary::from_base64_url("__4")
                .unwrap_or_else(|_| bytes_of(Arc::new(vec![])));
            let url_padded = temper_std::binary::from_base64_url("__4=")
                .unwrap_or_else(|_| bytes_of(Arc::new(vec![])));
            println!(
                "{} {} {} {}",
                temper_std::binary::to_base64(ff.clone()),
                temper_std::binary::to_base64_url(ff.clone()),
                temper_std::binary::to_hex(url_decoded.clone()),
                temper_core::bytes::len(&url_padded)
            );
            let odd =
                temper_std::binary::from_hex("abc").unwrap_or_else(|_| bytes_of(Arc::new(vec![])));
            let spaced = temper_std::binary::from_hex("ab cd")
                .unwrap_or_else(|_| bytes_of(Arc::new(vec![])));
            let mixed =
                temper_std::binary::from_hex("ABcd").unwrap_or_else(|_| bytes_of(Arc::new(vec![])));
            println!(
                "{} {} {}",
                temper_core::bytes::len(&odd),
                temper_core::bytes::len(&spaced),
                temper_std::binary::to_hex(mixed.clone())
            );
            let out = Arc::new(std::sync::RwLock::new(Vec::new()));
            temper_std::binary::append_uleb128(out.clone(), 624485);
            temper_std::binary::append_uleb128(out.clone(), 150);
            temper_std::binary::append_uleb128(out.clone(), -1);
            {
                let list2: temper_core::List<i64> =
                    Arc::new(vec![0, -1, 1, -2, 2147483647, -2147483648]);
                let length2 = temper_core::ListedTrait::len(&list2);
                let mut i4: i32 = 0;
                while i4 < length2 {
                    let v = temper_core::ListedTrait::get(&list2, i4);
                    i4 = i4.wrapping_add(1);
                    temper_std::binary::append_zigzag(out.clone(), v);
                }
            }
            let varints = temper_core::bytes::builder::to_bytes(&out);
            println!("{}", temper_std::binary::to_hex(varints.clone()));
            let reader = temper_std::binary::BytesReader::new(varints.clone(), None);
            println!(
                "{} {} {} {}",
                reader.read_uleb128().unwrap_or(-9),
                reader.read_uleb128().unwrap_or(-9),
                temper_std::binary::to_unsigned_string(reader.read_uleb128().unwrap_or(-9)),
                reader.position()
            );
            let zigzags = Arc::new(std::sync::RwLock::new(String::new()));
            {
                let mut i: i32 = 0;
                while i < 6 {
                    temper_core::string::builder::append(
                        &zigzags,
                        Arc::new(format!(" {}", reader.read_zigzag().unwrap_or(-9))),
                    );
                    i = i.wrapping_add(1);
                }
            }
            println!(
                "zigzag:{} {}",
                temper_core::string::builder::to_string(&zigzags),
                reader.remaining()
            );
            println!(
                "{} {} {}",
                temper_std::binary::zigzag_encode(2147483647),
                temper_std::binary::zigzag_encode(-2147483648),
                temper_std::binary::zigzag_decode(4294967295)
            );
            let sixty_five_bits = Arc::new(std::sync::RwLock::new(Vec::new()));
            {
                let mut i2: i32 = 0;
                while i2 < 9 {
                    temper_core::bytes::builder::append_u8(&sixty_five_bits, 128);
                    i2 = i2.wrapping_add(1);
                }
            }
            temper_core::bytes::builder::append_u8(&sixty_five_bits, 2);
            let too_long = temper_std::binary::BytesReader::new(
                temper_core::bytes::builder::to_bytes(&sixty_five_bits),
                None,
            );
            let truncated = temper_std::binary::BytesReader::new(
                bytes_of(Arc::new(vec![1, 229, 142])),
                Some(1),
            );
            println!(
                "{} {} {} {}",
                too_long.read_uleb128().unwrap_or(-9),
                too_long.position(),
                truncated.read_uleb128().unwrap_or(-9),
                truncated.position()
            );
            let r =
                temper_std::binary::BytesReader::new(bytes_of(Arc::new(vec![1, 2, 3, 4, 5])), None);
            println!(
                "{} {} {} {} {} {} {}",
                r.read_u16_be().unwrap_or(-1),
                r.read_u16_le().unwrap_or(-1),
                r.read_u16_be().unwrap_or(-1),
                r.position(),
                r.remaining(),
                temper_std::binary::to_hex(
                    r.read_bytes(1)
                        .unwrap_or_else(|_| bytes_of(Arc::new(vec![]))),
                ),
                r.remaining()
            );
            let past = temper_std::binary::BytesReader::new(bytes_of(Arc::new(vec![1])), Some(5));
            println!(
                "{} {} {}",
                past.read_u8().unwrap_or(-1),
                past.position(),
                past.remaining()
            );
            println!(
                "{} {} {} {}",
                temper_std::binary::to_unsigned_string(-1),
                temper_std::binary::compare_unsigned(-1, 1),
                temper_std::binary::compare_unsigned(1, -1),
                temper_std::binary::compare_unsigned(-2, -2)
            );
            let tenth = temper_std::binary::div_unsigned(-1, 10);
            let last_digit = temper_std::binary::rem_unsigned(-1, 10);
            let by_huge = temper_std::binary::div_unsigned(-1, -2);
            let small_by_huge = temper_std::binary::div_unsigned(5, -2);
            println!("{tenth} {last_digit} {by_huge} {small_by_huge}");
            Ok(())
        })
        .clone()
}

pub(crate) fn bytes_of(values: impl temper_core::ToList<i32>) -> Arc<[u8]> {
    let values = values.to_list();
    let b = Arc::new(std::sync::RwLock::new(Vec::new()));
    {
        let length = temper_core::ListedTrait::len(&values);
        let mut i: i32 = 0;
        while i < length {
            let v = temper_core::ListedTrait::get(&values, i);
            i = i.wrapping_add(1);
            temper_core::bytes::builder::append_u8(&b, v);
        }
    }
    temper_core::bytes::builder::to_bytes(&b)
}
