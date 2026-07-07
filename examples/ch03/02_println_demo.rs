// examples/ch03/02_println_demo.rs
// Rust 2024 edition

fn main() {
    // 基本打印
    println!("Hello, world!");

    // 多参数 (按顺序填入 {})
    println!("{} + {} = {}", 1, 2, 3);

    // 位置参数: {1} {0} 表示用第二个/第一个参数
    println!("{1} 在 {0} 之前", "前", "后");

    // 命名参数
    println!("{name} 今年 {age} 岁", name = "小明", age = 18);

    // Debug 输出 {:?} (需要类型实现 Debug)
    let arr = [1, 2, 3];
    println!("arr = {:?}", arr);

    // 多行字符串
    println!(
        "多行\n字符串\n支持\\n转义"
    );

    // 十六进制 / 二进制 / 八进制 / 指针
    println!("十六进制: {:x}", 255);    // ff
    println!("二进制:   {:b}", 10);     // 1010
    println!("八进制:   {:o}", 8);       // 10
    println!("指针地址: {:p}", &arr);    // 0x...

    // 宽度对齐 (左对齐 <, 右对齐 >, 居中 ^, 填充字符)
    println!("[{:<10}]", "左");   // [左        ]
    println!("[{:>10}]", "右");   // [        右]
    println!("[{:^10}]", "中");   // [    中    ]
    println!("[{:*^10}]", "中");  // [****中****]

    // 精度 (浮点数)
    println!("圆周率: {:.3}", 3.14159265);   // 3.142
    println!("大π:   {:.5}", 3.14159265);    // 3.14159

    // eprint / eprintln 输出到 stderr
    eprintln!("[错误] 这条输出到 stderr");
}