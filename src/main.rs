/* crabpulse */
enum FileType{
    Text,
    Bin,
    Csv,
}

fn average(nums : &Vec<f32>) -> f32 {
    let mut avg:f32 = 0.0;
    for value in nums {
        avg = avg + value;
    }
    avg / nums.len() as f32
}

fn main() {

    let file_type = FileType::Bin;

    let mut nums: Vec<f32> = Vec::new();

    for i in 0..10{
        nums.push(i as f32);
    }

    let avg = average(&nums);
    println!("Average: {avg}");

    match file_type {
        FileType::Text => println!("Text"),
        FileType::Bin => println!("Binary"),
        FileType::Csv => println!("CSV"),
    };
}
