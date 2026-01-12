use rand::Rng; // 引入随机数特质
use std::cmp::Ordering;
use std::io::{self, Write}; // 引入 IO 和 Write 用于 flush 输出流

fn main() {
    // 1. 生成 1-100 的随机数作为炸弹
    let bomb = rand::thread_rng().gen_range(1..=100);
    
    // 初始范围
    let mut min = 1;
    let mut max = 100;
    
    println!("========================================");
    println!("       💣 欢迎来到数字炸弹游戏 💣       ");
    println!("    炸弹已经埋好，范围是 1 - 100    ");
    println!("========================================");

    loop {
        // 2. 显示当前范围提示
        print!("请输入一个数字 ({}-{}): ", min, max);
        // 刷新 stdout 确保提示文字在输入前显示
        io::stdout().flush().expect("无法刷新 stdout");

        // 3. 读取用户输入
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("读取行失败");

        // 4. 解析输入（处理非数字的情况）
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("⚠️  请输入有效的整数！");
                continue;
            }
        };

        // 5. 检查输入是否在逻辑范围内
        if guess < min || guess > max {
            println!("🚫 数字不在当前范围内 ({}-{})，请重新输入！", min, max);
            continue;
        }

        // 6. 核心逻辑比较
        match guess.cmp(&bomb) {
            Ordering::Less => {
                println!("Result: 太小了，安全。");
                min = guess + 1; // 更新下限（派对玩法通常直接用 guess，这里为了逻辑严密用 guess+1）
            }
            Ordering::Greater => {
                println!("Result: 太大了，安全。");
                max = guess - 1; // 更新上限
            }
            Ordering::Equal => {
                // 7. 命中炸弹，显示爆炸效果
                show_explosion();
                println!("💥 轰！！！你踩到了数字炸弹: {} 💥", bomb);
                println!("游戏结束。");
                break;
            }
        }
        
        // 边界检查：如果 min > max，说明只剩下一个数字了，还没猜中就是那个数字
        if min > max {
            println!("只剩下一个数字了... 看来炸弹就是 {}", bomb);
            show_explosion();
            break;
        }
    }
}

// 简单的 ASCII 爆炸特效函数
fn show_explosion() {
    println!(r#"
         _.-^^---....,,--       
     _--                  --_  
    <                        >)
    |                         | 
     \._                   _./  
        ```--. . , ; .--'''       
              | |   |             
           .-=||  | |=-.   
           `-=#$%&%$#=-'   
              | ;  :|     
     _____.,-#%&$@%#&#~,._____
    "#);
}