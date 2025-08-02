fn main() {
    //print new line
    println!("------------------------");
    let a: i32 = 100;
    let b = 200;
    println!("integer with explicit type: {}", a);
    println!("integer with explicit type: {}", b);

    println!("------------------------");
    let temp: f64 = 3.14576987908809769789;
    let presure: f32 = 10.2321984921893;
    println!("floating-point number: {}", temp);
    println!("floating-point number: {}", presure);

    println!("------------------------");
    let balance: i32 = -500;
    let age: u8 = 32;
    println!("signed integer: {}", balance);
    println!("unsigned integer: {}", age);
    let small_signed_number: i8 = 127;
    let medium_unsigned_number: u16 = 65535;
    println!("small signed number: {}", small_signed_number);
    println!("medium unsigned number: {}", medium_unsigned_number);

    println!("------------------------");
    let is_active: bool = true;
    let is_logged_in: bool = false;
    println!("is active: {}", is_active);
    println!("is logged in: {}", is_logged_in);

    println!("------------------------");
    let letter: char = 'R';
    let emoji: char = '😊';
    let greeting: String = "Hello, world!".to_string();
    println!("Letter: {}", letter);
    println!("Emoji: {}", emoji);
    println!("Greeting: {}", greeting);

    println!("------------------------");
    let x = 5;
    let name = "Alice";
    let age = 30;
    println!("The value of x is: {}", x);
    println!("My name is {} and I am {} years old.", name, age);
    println!(
        "{0} is a friend of {1}. And {1} is also a friend of {0}.",
        "Alice", "Bob"
    );

    println!("------------------------");
    let immutable_var = 10;
    // immutable_var = 20; // บรรทัดนี้จะทำให้เกิด error ตอนคอมไพล์
    println!("Immutable variable value: {}", immutable_var);
    // 'mutable_var' สามารถเปลี่ยนแปลงค่าได้เพราะมี 'mut'
    let mut mutable_var = 15;
    println!("Original value: {}", mutable_var);
    mutable_var = 25; // เปลี่ยนค่าได้
    mutable_var += 5; // เพิ่มค่าอีก 5
    mutable_var *= 2; // คูณด้วย 2
    mutable_var -= 10; // ลบ 10
    mutable_var /= 5; // หารด้วย 5
    println!("Mutable variable value: {}", mutable_var);

    /*
     * Constants (ค่าคงที่)
     */
    // ประกาศค่าคงที่ ต้องระบุชนิดข้อมูล (type annotation)
    println!("------------------------");
    const MAX_POINTS: u32 = 100_000;
    const MIN_POINTS: u32 = 0;
    // ค่าคงที่ไม่สามารถเปลี่ยนแปลงได้
    // MAX_POINTS = 200_000; // บรรทัดนี้จะทำให้เกิด error ตอนคอมไพล์
    println!("The maximum points are: {}", MAX_POINTS);
    println!("The minimum points are: {}", MIN_POINTS);

    /*
     * Variable Shadowing (การบดบังตัวแปร)
     */
    println!("------------------------");
    let x = 5;
    println!("The value of x is: {}", x); // แสดงผล 5
    // 'x' ตัวใหม่นี้จะ "บดบัง" (shadow) 'x' ตัวเดิม
    // เราสามารถเปลี่ยนชนิดข้อมูลได้ด้วย
    let x = "hello";
    println!("The value of x is now: {}", x); // แสดงผล "hello"

    /*
     * Scopes and Blocks (ขอบเขตและบล็อก)
     */
    println!("------------------------");
    let outer_var = "I'm outside";
    {
        // เริ่ม scope ใหม่
        let inner_var = "I'm inside";
        println!("{}", outer_var); // เข้าถึงตัวแปรภายนอกได้
        println!("{}", inner_var); // เข้าถึงตัวแปรภายในได้
    } // จบ scope
    println!("{}", outer_var);
    println!("------------------------");
    // println!("{}", inner_var); // บรรทัดนี้จะ error เพราะ 'inner_var' อยู่นอก scope แล้ว

    // use type alias
    let distance: Kilometers = 42;
    let another_distance: i32 = 100;
    println!("Distance in kilometers: {}", distance);
    println!("Another distance in i32: {}", another_distance);
    println!("------------------------");
    // การจัดการข้อผิดพลาด
    match divide(10.0, 2.0) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }

    match divide(10.0, 0.0) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}

// Type Aliases
type Kilometers = i32;

/*
* Rust Error Codes (การจัดการข้อผิดพลาด)
*/
// Rust เน้นการจัดการข้อผิดพลาดผ่าน Result<T, E> และ Option<T> enum แทนการใช้ error code แบบดั้งเดิม
fn divide(numerator: f64, denominator: f64) -> Result<f64, &'static str> {
    if denominator == 0.0 {
        // คืนค่า Error
        Err("Cannot divide by zero!")
    } else {
        // คืนค่าที่สำเร็จ
        Ok(numerator / denominator)
    }
}

/*
* Compiler Directives like allow (แอตทริบิวต์ของคอมไพเลอร์)
*/
// #[allow(dead_code)] จะบอกคอมไพเลอร์ให้เมินเฉยต่อโค้ดที่ไม่ได้ถูกเรียกใช้
// #[allow(unused_variables)] จะบอกให้เมินเฉยต่อตัวแปรที่ประกาศแต่ไม่ได้ใช้
#[allow(dead_code)]
#[allow(unused_variables)]
fn unused_function() {
    #[allow(unused_variables)]
    let unused_var = 42; // ตัวแปรที่ไม่ได้ใช้งาน
    println!("This function is not used, but Rust won't complain.");
}
