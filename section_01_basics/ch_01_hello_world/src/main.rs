fn main() {
    // print new line
    println!("Hello, world!");
    println!("Welcome {}", "Mean");

    // continue
    print!("Hello ");
    print!("World!");

    // insert value to string
    println!("Welcome {} {}", "Mean", "Jyaaa");

    // {0} is first argument , {1} is second argument
    println!(
        "{0} is a friend of {1}. and {1} is also a friend of {0}",
        "Mean", "Ryu"
    );
    println!("--Named Argument--");
    println!("My name is {name}", name = "Mean");
    println!(
        "I am {old} years old. I live in {city}",
        old = 32,
        city = "Saraburi"
    );

    println!("--Formatting Number--");
    println!("Pi is approximately {value:.2}", value = 3.14159);

    println!("Number with paddind: {:05}", 32); // show 00032
    println!("Binary: {:b}", 32); // show binary
    println!("Hexadecimal: {:x}", 32); // show hex
    println!("Octal: {:o}", 32); // show oct

    println!("Left aligned: '{:<10}'", "Hello");
    println!("Right aligned: '{:>10}'", "Hello");
    println!("Center aligned: '{:^10}'", "Hello");

    println!("--Escape Character--");
    println!("Quote: \"Hello World\"");
    println!("Backslash: \\");
    println!("Newline: \nSecond Line");
    println!("Tab: \tTabbed Text");
}
