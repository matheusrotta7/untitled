use std::io;
use std::io::Write;
use std::{thread, time};
use std::cmp::max;
use crossterm::event::{poll, read, Event, KeyCode};
use std::time::Duration;




fn main() {

    println!("Hello, world! My friend, I am rusty");
    let a: i32 = 2*2;

    println!("The value of a is: {}", a);

    for i in 0..10 {
        println!("Cur value of i: {}", i)
    }

    let sleep_duration = time::Duration::from_millis(50);
    let now = time::Instant::now();

    let mut x: i32 = 1;
    let mut y: i32 = 1;
    let a: i32 = -1;
    let y0: i32 = 1;
    let mut v: i32 = 0;
    let mut jtime: i32 = 0;

    let ceil: i32 = 50;

    for i in (0..200) {
        x += 1;
        jtime += 1;
        // thread::sleep(sleep_duration);

        clearscreen::clear().expect("failed to clear screen");
        y = y0 + v*jtime + a*jtime*jtime;
        y = max(y, 1);
        for k in (0..ceil - y) {
            println!(); //skip lines to give impression of height
        }
        for j in (0..x) {
            print!(" "); //horizontal movement
        }
        print!("A");
        io::stdout().flush().unwrap();
        if poll(Duration::from_millis(20)).unwrap() {
            if let Event::Key(key_event) = read().unwrap() {
                match key_event.code {
                    KeyCode::Char(' ') => {
                        v = 10;
                        jtime = 0;
                    },
                    _ => {}
                }
            }
        }

        thread::sleep(sleep_duration);

    }


}
