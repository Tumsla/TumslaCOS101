use std::fs::File;
use std::io;
use std::io::Read;

// administrator sees the whole database
fn admin() {
    let mut f = File::open("globacom_db.sql").unwrap();
    let mut text = String::new();
    f.read_to_string(&mut text).unwrap();
    println!("{}", text);
}

// project manager sees the project table
fn manager() {
    let mut f = File::open("project_tb.sql").unwrap();
    let mut text = String::new();
    f.read_to_string(&mut text).unwrap();
    println!("{}", text);
}

// employee sees the staff table
fn employee() {
    let mut f = File::open("staff_tb.sql").unwrap();
    let mut text = String::new();
    f.read_to_string(&mut text).unwrap();
    println!("{}", text);
}

// customer sees the customer table
fn customer() {
    let mut f = File::open("customer_tb.sql").unwrap();
    let mut text = String::new();
    f.read_to_string(&mut text).unwrap();
    println!("{}", text);
}

// vendor sees the dataplan table
fn vendor() {
    let mut f = File::open("dataplan_tb.sql").unwrap();
    let mut text = String::new();
    f.read_to_string(&mut text).unwrap();
    println!("{}", text);
}

fn main() {
    println!("Who are you?");
    println!("1 admin, 2 manager, 3 employee, 4 customer, 5 vendor");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).unwrap();

    if choice.trim() == "1" {
        admin();
    } else if choice.trim() == "2" {
        manager();
    } else if choice.trim() == "3" {
        employee();
    } else if choice.trim() == "4" {
        customer();
    } else if choice.trim() == "5" {
        vendor();
    } else {
        println!("wrong choice");
    }
}