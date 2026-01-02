pub enum MyEnumA {
    FieldA1(String),
    FieldA2(String),
}

pub enum MyEnumB {
    FieldB1 { field: MyEnumA },
    FieldB2(String),
}

fn main() {
    let my_enum: MyEnumB = MyEnumB::FieldB1 {
        field: MyEnumA::FieldA1("value".to_string()),
    };

    match my_enum {
        MyEnumB::FieldB1 { field } => match field {
            MyEnumA::FieldA1(value) => println!("{}", value),
            MyEnumA::FieldA2(value) => println!("{}", value),
        },
        MyEnumB::FieldB2(value) => println!("{}", value),
    }
}
