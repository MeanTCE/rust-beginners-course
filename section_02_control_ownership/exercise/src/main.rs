mod calculate;

fn main() {
    let apple_price: f64 = 15.50;
    let apple_quantity: u32 = 5;

    let banana_price: f64 = 8.75;
    let banana_quantity: u32 = 8;

    let total_apple = calculate::calculate_item_total(apple_price, apple_quantity);
    let total_banana = calculate::calculate_item_total(banana_price, banana_quantity);

    let grand_total = total_apple + total_banana;

    println!("Total Apple price: {:.2}", total_apple);
    println!("Total Banana price: {:.2}", total_banana);
    println!("Total price: {:.2} bath", grand_total);
}
