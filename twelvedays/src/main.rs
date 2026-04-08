use num2words::Num2Words;

fn first_letter_upper(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}

fn twelvedays(day: String, sender: String, days: Vec<String>) {
    for n in 1..=days.len() {
        println!(
            "On the {} day of {},",
            Num2Words::new(n as u32)
                .ordinal()
                .to_words()
                .expect("Invalid nth term"),
            day
        );
        println!("{} sent to me", sender);
        for i in (1..=n).rev() {
            if i == 1 {
                continue;
            }
            println!(
                "{} {}",
                first_letter_upper(
                    Num2Words::new(i as u32)
                        .to_words()
                        .expect("Error while for looping n!")
                        .as_str()
                ),
                days[i - 1]
            )
        }
        let pre = if n == 1 { "A" } else { "And a" };
        println!(
            "{} {}{}",
            pre,
            days[0],
            if n == days.len() { "" } else { "\n" }
        );
    }
}

fn main() {
    let day = "Christmas";
    let sender = "My true love";
    let days = [
        "partridge in a pear tree",
        "turtle doves",
        "French hens",
        "calling birds",
        "gold rings",
        "geese a-laying",
        "swans a-swimming",
        "maids a-milking",
        "ladies dancing",
        "lords a-leaping",
        "pipers piping",
        "drummers drumming",
    ];

    twelvedays(
        day.to_string(),
        sender.to_string(),
        days.iter().map(|&s| s.to_string()).collect(),
    );
}
