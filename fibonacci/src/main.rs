use std::io::{self, Write};

fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut buf = String::new();
    io::stdin()
        .read_line(&mut buf)
        .expect("Failed to read line!");
    buf
}

fn f2k(fk: u128, fko: u128) -> u128 {
    fk * ((2 * fko) - fk)
}

fn f2ko(fk: u128, fko: u128) -> u128 {
    (fko * fko) + (fk * fk)
}

fn fib(n: u128) -> (u128, u128) {
    if n == 0 {
        return (0, 1);
    }

    let (fk, fko) = fib(n / 2);

    let f2k = f2k(fk, fko);
    let f2ko = f2ko(fk, fko);

    if n % 2 == 1 {
        (f2ko, f2k + f2ko)
    } else {
        (f2k, f2ko)
    }
}

fn main() {
    let n = match read_input("n: ").trim().parse::<u128>() {
        Ok(e) => e,
        Err(_) => {
            eprintln!("Must be 0 or greater!");
            return;
        }
    };
    println!("{}", fib(n).0);
}
