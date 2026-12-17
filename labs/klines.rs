//! A toy partial-state recall mechanism, not a model of cognition.

fn recall(current: u8, remembered: u8, scope: u8) -> u8 {
    (current & !scope) | (remembered & scope)
}

fn oracle(current: u8, remembered: u8, scope: u8) -> u8 {
    let current_bits = format!("{current:05b}");
    let remembered_bits = format!("{remembered:05b}");
    let scope_bits = format!("{scope:05b}");
    let result: String = current_bits.chars().zip(remembered_bits.chars())
        .zip(scope_bits.chars())
        .map(|((now, old), in_scope)| if in_scope == '1' { old } else { now })
        .collect();
    u8::from_str_radix(&result, 2).expect("five binary digits")
}

fn main() {
    if std::env::args().skip(1).eq(["--test".to_owned()]) {
        for current in 0..32 {
            for remembered in 0..32 {
                for scope in 0..32 {
                    assert_eq!(recall(current, remembered, scope),
                               oracle(current, remembered, scope));
                }
            }
        }
        println!("32768 recall comparisons passed");
    } else {
        let current = 0b10001;
        let first = recall(current, 0b00110, 0b00111);
        let second = recall(first, 0b01000, 0b01100);
        for (label, state) in [("initial", current), ("cue A", first), ("cue B", second)] {
            println!("{label}: {state:05b}");
        }
    }
}
