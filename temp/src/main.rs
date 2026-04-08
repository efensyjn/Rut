use std::io::{self, Write};

enum TempType {
    Celsius,
    Fahrenheit,
    Kelvin,
}

impl TempType {
    fn parse_inp_type(inp: &str) -> Result<TempType, &str> {
        let inp = inp.trim();
        if inp.eq_ignore_ascii_case("celsius") || inp.eq_ignore_ascii_case("c") {
            Ok(TempType::Celsius)
        } else if inp.eq_ignore_ascii_case("fahrenheit") || inp.eq_ignore_ascii_case("f") {
            Ok(TempType::Fahrenheit)
        } else if inp.eq_ignore_ascii_case("kelvin") || inp.eq_ignore_ascii_case("k") {
            Ok(TempType::Kelvin)
        } else {
            Err("Type must be celsius or c, fahrenheit or f, kelvin or k!")
        }
    }
}

fn read_input(prompt: &str) -> String {
    print!("{} ", prompt.trim());
    io::stdout().flush().unwrap();
    let mut buf = String::new();
    io::stdin()
        .read_line(&mut buf)
        .expect("Failed to read line!");
    buf
}

fn theoretically_possible(n: f64) -> bool {
    n >= 0.0
}

fn celsius_to_fahrenheit(n: f64) -> f64 {
    (n * (9.0 / 5.0)) + 32.0
}

fn fahrenheit_to_celsius(n: f64) -> f64 {
    (n - 32.0) * (5.0 / 9.0)
}

fn celsius_to_kelvin(n: f64) -> f64 {
    n + 273.15
}

fn kelvin_to_celsius(n: f64) -> f64 {
    n - 273.15
}

fn read_inp_type(prompt: &str) -> TempType {
    loop {
        match TempType::parse_inp_type(&read_input(prompt)) {
            Ok(t) => return t,
            Err(e) => {
                eprintln!("{}", e);
                continue;
            }
        }
    }
}

fn run_loop() {
    let inp_type = read_inp_type("Temperature type:");

    let inp_temp: f64;

    loop {
        inp_temp = match read_input("Temperature:").trim().parse() {
            Ok(n) => n,
            Err(_) => {
                eprintln!("Input must be a number!");
                continue;
            }
        };
        break;
    }

    println!("----------");

    let k: f64 = match inp_type {
        TempType::Celsius => {
            let k = celsius_to_kelvin(inp_temp);
            println!("Fahrenheit: {:.2}F", celsius_to_fahrenheit(inp_temp));
            println!("Kelvin: {:.2}K", k);
            k
        }
        TempType::Fahrenheit => {
            let c = fahrenheit_to_celsius(inp_temp);
            let k = celsius_to_kelvin(c);
            println!("Celsius: {:.2}C", c);
            println!("Kelvin: {:.2}K", k);
            k
        }
        TempType::Kelvin => {
            let c = kelvin_to_celsius(inp_temp);
            let k = inp_temp;
            println!("Celsius: {:.2}C", c);
            println!("Fahrenheit: {:.2}F", celsius_to_fahrenheit(c));
            k
        }
    };

    if !theoretically_possible(k) {
        println!("(Temperature is theoretically impossible!)");
    }

    println!("----------");
}

fn main() {
    run_loop();
}
