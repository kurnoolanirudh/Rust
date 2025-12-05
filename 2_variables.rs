fn main() {
    // all variable by default immutable in rust
    let num: i32 = 1;

    // to print a integer
    println!("{}", num);

    // to make a variable mutable
    // shadowing is allowed in rust
    let mut num = 2;

    println!("{}", num);

    num += 1;

    println!("{}", num);
}
