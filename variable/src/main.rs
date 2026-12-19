fn main() {
    let number = 5; // immutable (cannot be changed) variable
    println!("The number is: {}", number);
    let mut fruit = 2; // mutable (can be changed) variable
    println!("The fruit is before change: {}", fruit);
    fruit = 10;
    println!("The fruit is after change: {}", fruit);
}
