#[derive(toasty::IntoValue)]
enum r#Assign {
    #[column(variant = "open")]
    Todo,
}

fn main() {
    assert_eq!(toasty::stmt::Value::from(&Assign::Todo), "open");
    let _ = toasty::sql::query("SELECT ?1").bind(Assign::Todo);
}
