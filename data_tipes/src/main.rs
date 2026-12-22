fn main() {
    let name = "John Doe";
    let age = 30;
    let height = 175.5;
    println!("Hello, {}! You are {} years old and {} cm tall.", name, age, height);

    let is_teacher = true;
    let grade = 'A';
    println!("Is {} a teacher? {}", name, is_teacher);
    println!("{}'s grade is {}.", name, grade);

    let big = 1_000_000;
    let hex = 0xFF;
    println!("Big number: {}, Hexadecimal: {}", big, hex);

    let small: u8 = 255;
    println!("Small number (u8): {}", small);

    let float_num: f32 = 3.14;
    println!("Float number (f32): {}", float_num);

    let complex_num: (i32, f64) = (10, 20.5);
    println!("Complex number: ({}, {})", complex_num.0, complex_num.1);

    let array: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Array: {:?}", array);

    let tuple: (i32, f64, char) = (42, 3.14, 'R');
    println!("Tuple: {:?}", tuple);

    let string = String::from("Hello, Rust!");
    println!("String: {}", string);

}
