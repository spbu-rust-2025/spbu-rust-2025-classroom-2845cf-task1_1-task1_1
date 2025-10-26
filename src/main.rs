use std::io;

fn main() {
    let mut st = String::new();

    io::stdin().read_line(&mut st).expect("s");
    let s = st.trim(); //kkkklk
    let mut nearr = s.split(' ');
    
    let f = nearr.next().expect("ss");
    let l = nearr.next().expect("ss");
    let a: i32 = f.parse().expect("ss");
    let b: i32 = l.parse().expect("ss");

    println!("{}", a + b);
}
