use std::{
    io::{self, Write},
    u128::MAX,
};

fn read_input(prompt: &str) -> String {
    loop {
        print!("{} ", prompt.trim());
        io::stdout().flush().unwrap();
        let mut buf = String::new();
        match io::stdin().read_line(&mut buf) {
            Ok(0) => {
                continue;
            }
            Ok(_) => {
                return buf;
            }
            Err(e) => {
                eprintln!("Unexpected error: {}", e);
                continue;
            }
        }
    }
}

struct LabeledChar {
    character: char,
    label: Option<u8>,
    upper: bool,
}

impl LabeledChar {
    fn new(character: char) -> LabeledChar {
        let upper = character.is_ascii_uppercase();
        LabeledChar {
            character,
            upper,
            label: {
                if !character.is_ascii_alphabetic() {
                    None
                } else if upper {
                    Some(character as u8 - b'A')
                } else {
                    Some(character as u8 - b'a')
                }
            },
        }
    }

    fn from_label(label: u32) -> LabeledChar {
        LabeledChar {
            character: (label.rem_euclid(26) as u8 + b'a') as char,
            upper: false,
            label: Some(label.rem_euclid(26) as u8),
        }
    }

    fn label_add(&mut self, shift: i32) {
        if let Some(n) = self.label {
            let new_label = (n as i32 + shift).rem_euclid(26) as u8;

            self.label = Some(new_label);
            self.character = (new_label + if self.upper { b'A' } else { b'a' }) as char;
        }
    }
}

fn caesar(i: &str, a: i32) -> String {
    let mut r = String::new();
    for c in i.chars() {
        let mut lc = LabeledChar::new(c);
        lc.label_add(a);
        r.push(lc.character);
    }
    r
}

fn vigenere(p: &str, k: &str, d: bool) -> String {
    if k.is_empty() {
        return String::from(p);
    }
    let mut r = String::new();
    let kl = k.len();
    let mut e: usize = 0;
    for c in p.chars() {
        let mut lc = LabeledChar::new(c);
        if lc.label.is_some() {
            let kc = LabeledChar::new(match k.chars().nth(e.rem_euclid(kl)) {
                Some(n) => n,
                None => {
                    r.push(c);
                    continue;
                }
            });
            lc.label_add(match kc.label {
                Some(n) => {
                    if d {
                        n as i32 * -1
                    } else {
                        n as i32
                    }
                }
                None => {
                    r.push(c);
                    continue;
                }
            });
            e += 1;
        }
        r.push(lc.character);
    }
    r
}

fn base26(n: u128) -> String {
    let mut result = Vec::new();
    let mut number = n;
    while number > 0 {
        let acting_number = number - 1;
        let character = (acting_number % 26) as u8 + b'a';
        number = acting_number / 26;
        result.push(character);
    }
    result.reverse();
    String::from_utf8(result).unwrap()
}

fn getTwofaced(face: &str, back: &str) -> String {
    let mut key = String::new();

    let face_chars: Vec<char> = face.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    let back_chars: Vec<char> = back.chars().filter(|c| c.is_ascii_alphabetic()).collect();

    let len = std::cmp::min(face_chars.len(), back_chars.len());

    for i in 0..len {
        let p = face_chars[i].to_ascii_lowercase() as i32 - 'a' as i32;
        let c = back_chars[i].to_ascii_lowercase() as i32 - 'a' as i32;

        let k_val = (c - p).rem_euclid(26);
        key.push((k_val as u8 + b'a') as char);
    }

    key
}

fn main() {
    let face = read_input("Face: ");
    let back = read_input("Back: ");
    let key = getTwofaced(face.trim(), back.trim());
    println!("Key: {}", key);
}
