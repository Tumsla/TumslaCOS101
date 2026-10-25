use std::io::Write;

fn main() {
    let names = [
    "Aigbogun Alamba Daudu", "Murtala Afeez Bendu", "Okorocha Calistus Ogbona", "Adewale Jimoh Akanbi", "Osazuwa Faith Etieye"
    ]; 

    let ministry = ["Internal Affairs", "Justice", "Defense", "Power & Steel",
    "Petroleum"];

    let zone = [
    "South West", "North East", "South South", "South West", "South East"];

    
    
    
    let mut file = std::fs::File::create("minister_table.csv")
    .expect("Failed to create table");
    file.write_all("Commissioner,Ministry,Zone\n".as_bytes()).expect("write failed");
    file.write_all(names[0].as_bytes()).expect("write failed");
    file.write_all(ministry[0].as_bytes()).expect("write failed");
    file.write_all(zone[0].as_bytes()).expect("write failed");
    file.write_all("\n".as_bytes()).expect("write failed");
    file.write_all(names[1].as_bytes()).expect("write failed");
    file.write_all(ministry[1].as_bytes()).expect("write failed");
    file.write_all(zone[1].as_bytes()).expect("write failed");
    file.write_all("\n".as_bytes()).expect("write failed");
    file.write_all(names[2].as_bytes()).expect("write failed");
    file.write_all(ministry[2].as_bytes()).expect("write failed");
    file.write_all(zone[2].as_bytes()).expect("write failed");
    file.write_all("\n".as_bytes()).expect("write failed");
    file.write_all(names[3].as_bytes()).expect("write failed");
    file.write_all(ministry[3].as_bytes()).expect("write failed");
    file.write_all(zone[3].as_bytes()).expect("write failed");
    file.write_all("\n".as_bytes()).expect("write failed");
    file.write_all(names[4].as_bytes()).expect("write failed");
    file.write_all(ministry[4].as_bytes()).expect("write failed");
    file.write_all(zone[4].as_bytes()).expect("write failed");
    file.write_all("\n".as_bytes()).expect("write failed");

    
}