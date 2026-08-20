use std::{f32::consts::PI, io};

fn chengshu(n:u64) -> Result<u64, String> {
    match n{
        0 | 1 => Ok(1),
        _ => {
            let Sub = chengshu(n-1)?;   
            Ok(n*Sub)
        }
    }
}

fn main(){
    let mut a = String::new();
    io::stdin().read_line(&mut a).expect("失败");

    let n = match a.trim().parse(){
        Ok(num) => num,
        Err(_) => {
            println!("非法");
            return;
        }
    };

    match  chengshu(n){
        Ok(o) => println!("{}！ = {}",n , o),
        Err(e) => println!("失败: {}", e),
    }
}