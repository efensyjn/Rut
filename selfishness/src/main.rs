fn take_ownership(a: String) {
    println!("{}", a);
}

fn main() {
    let s = String::from("Hello");
    take_ownership(s);
}
