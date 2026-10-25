use std::io::Write;

fn main() {
    let names = [
    "Oluchi Mordi", "Adams Aliyu", "Shania Bolade", "Adekunle Gold", "Blanca Edemoh"
    ]; 

    let matric_number = ["ACC10211111", "EC010110101", "CSC10328828", "EEE11020202",
    "MEE10202001"];

    let departments = [
    "Accounting", "Economics", "Computer", "Electrical", "Mechanical"];

    let levels = ["300", "100", "200", "200", "100"];

    println!("Student Name, Matric. Number, Department, Level");

for i in 0..5 {
    println!("{}, {}, {}, {}", names[i], matric_numbers[i], departments[i], levels[i]);
}
    
    
    let mut file = std::fs::File::create("student_table.csv")
    .expect("Failed to create table");
    file.write_all("Student Name,Matric. Number,Department,Level\n".as_bytes()).expect("write failed");
    file.write_all(names[0].as_bytes()).expect("write failed");
    file.write_all(matric_number[0].as_bytes()).expect("write failed");
    file.write_all(departments[0].as_bytes()).expect("write failed");
    file.write_all(levels[0].as_bytes()).expect("write failed");
    file.write_all("\n".as_bytes()).expect("write failed");
    file.write_all(names[1].as_bytes()).expect("write failed");
    file.write_all(matric_number[1].as_bytes()).expect("write failed");
    file.write_all(departments[1].as_bytes()).expect("write failed");
    file.write_all(levels[1].as_bytes()).expect("write failed");
    file.write_all("\n".as_bytes()).expect("write failed");
    file.write_all(names[2].as_bytes()).expect("write failed");
    file.write_all(matric_number[2].as_bytes()).expect("write failed");
    file.write_all(departments[2].as_bytes()).expect("write failed");
    file.write_all(levels[2].as_bytes()).expect("write failed");
    file.write_all("\n".as_bytes()).expect("write failed");
    file.write_all(names[3].as_bytes()).expect("write failed");
    file.write_all(matric_number[3].as_bytes()).expect("write failed");
    file.write_all(departments[3].as_bytes()).expect("write failed");
    file.write_all(levels[3].as_bytes()).expect("write failed");
    file.write_all("\n".as_bytes()).expect("write failed");
    file.write_all(names[4].as_bytes()).expect("write failed");
    file.write_all(matric_number[4].as_bytes()).expect("write failed");
    file.write_all(departments[4].as_bytes()).expect("write failed");
    file.write_all(levels[4].as_bytes()).expect("write failed");
    file.write_all("\n".as_bytes()).expect("write failed");

    
}

