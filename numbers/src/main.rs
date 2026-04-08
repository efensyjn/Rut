use std::io;

fn check_prime(n: u32) -> bool {
    if n <= 1 {
        return false;
    }
    if n <= 3 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }

    let mut i = 5;
    while i * i <= n {
        if n % i == 0 || n % (i + 2) == 0 {
            return false;
        }
        i += 6
    }
    true
}

fn main() {
    let mut n = String::new();
    io::stdin().read_line(&mut n).expect("Failed to read line");
    let n: u32 = n.trim().parse().unwrap_or(0);
    if n == 0 {
        return;
    }

    let mut count = 0;
    let mut candidate = 1;
    while count != n {
        candidate += 1;
        if check_prime(candidate) {
            count += 1;
        }
    }
    println!("{}", candidate);
}
