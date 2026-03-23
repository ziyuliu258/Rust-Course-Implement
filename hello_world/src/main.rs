fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn greet_world() {
    let germany = "Grüß Gott!";
    let chinese = "世界，你好！";
    let english = "Hello, World!";
    let regions = [germany, chinese, english];
    for region in regions.iter() {
        println!("{}", &region)
    }
}

fn main() {
    let c = add(5, 6);
    println!("The sum of 5 and 6 is: {}", &c);

    // println!("Hello, world!");
    // let sum = add(5, 7);
    // println!("The sum of 5 and 7 is: {}", sum);
    greet_world();
}

