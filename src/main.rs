use std::io;

fn main() {
    let drinks:i32 = input_helper("Number of drinks: ").trim().parse().expect("Invalid input");
    let is_same:bool = input_helper("Were these the same drinks? (y/n): ").to_lowercase().starts_with("y");
    let mut grams:f32 = 0f32;

    if is_same {
        let vol:f32 = input_helper("Volume in %: ").trim().parse().expect("Invalid input");
        let ml:f32 = input_helper("Amount in ml: ").trim().parse().expect("Invalid input");

        //grams = calc(vol, ml) * drinks as f32;

        for x in 1..drinks + 1 {
            grams += calc(vol, ml);
            println!("Alcohol after {} drinks: {:.2}g", x, grams);
        }
        println!("Final alcohol after {} drinks: {:.2}g", drinks, grams);
        return;
    }

    for x in 1..=drinks {
        let vol:f32 = input_helper("Volume in %: ").trim().parse().expect("Invalid input");
        let ml:f32 = input_helper("Amount in ml: ").trim().parse().expect("Invalid input");

        grams += calc(vol, ml);
        println!("Alcohol after {} drinks: {:.2}g\n", x, grams);
    }
    println!("Final alcohol after {} drinks: {:.2}g", drinks, grams);
}

fn calc(vol:f32, ml:f32) -> f32 {
    const DENSITY:f32 = 0.8;
    vol / 100f32 * ml * DENSITY
}

fn input_helper(prompt:&str) -> String {
    let mut input = String::new();
    println!("{}", prompt);
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input
}
