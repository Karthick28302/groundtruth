fn average(nums: &[f64]) -> f64 {
    let total: f64 = nums.iter().sum();
    total / nums.len() as f64
}

fn main() {
    let scores = [0.8, 0.6, 1.0];
    println!("Average: {}", average(&scores));

    let empty: [f64; 0] =[];
    println!("Empty average: {}", average(&empty));
}