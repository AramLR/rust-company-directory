pub mod company;

use std::io::{self, stdin};
use strum::IntoEnumIterator;

use crate::company::{Company, Dept, Employee};

const SEPARATOR: &str = "=======================";
const WELCOME_MSG: &str = "Welcome to Company Directory\nPlease choose an operation.";
const OPTS_TABLE: &str = "
+--------------------+-------------------------------------------------------------------------------------------------+
|     Operation      |                                           Description                                           |
+--------------------+-------------------------------------------------------------------------------------------------+
| Add                | Adds a new employee to the directory by giving it the employee's name and associated department |
| List by department | Lists all the employees in the selected department, sorted by alphabetical order                |
| List all           | Lists all the employees in the company, sorted by alphabetical order and grouped by department  |
+--------------------+-------------------------------------------------------------------------------------------------+

";

enum Opts {
    Add,
    ListByDept(Dept),
    ListAll,
}

fn get_dept() -> Dept {
    println!("Please, enter the name of the department:");

    println!("{}", SEPARATOR);
    println!("Existing departments");
    println!("{}", SEPARATOR);
    for department in Dept::iter() {
        println!("- {}", department);
    }

    let mut chosen_dept: String = String::new();

    io::stdin().read_line(&mut chosen_dept).expect(
        "An error ocurred while reading your input. Your input should contain only UTF-8 text",
    );
    chosen_dept = chosen_dept.to_lowercase().replace(' ', "");

    match chosen_dept.as_str() {
        _ if chosen_dept.contains("hr") => Dept::HR,
        _ if chosen_dept.contains("it") => Dept::IT,
        _ if chosen_dept.contains("marketing") => Dept::Marketing,
        _ if chosen_dept.contains("sells") => Dept::Sells,
        _ if chosen_dept.contains("finance") => Dept::Finance,
        _ => {
            println!("That department does not exist");
            get_dept()
        }
    }
}

fn get_opt(welcome_msg: &bool) -> Opts {
    let mut opt = String::new();

    if *welcome_msg {
        println!("{}", SEPARATOR);
        println!("{}", WELCOME_MSG);
        println!("{}", SEPARATOR);
    }

    println!("Choose an operation\n: {}", OPTS_TABLE);

    io::stdin().read_line(&mut opt).expect(
        "An error ocurred while reading your input. The input should contain only UTF-8 text",
    );
    opt = opt.to_lowercase().replace(' ', "");
    println!("DEBUG 'opt': {}", opt);

    match opt.as_str() {
        _ if opt.contains("add") => Opts::Add,
        _ if opt.contains("listbydepartment") => Opts::ListByDept(get_dept()),
        _ if opt.contains("listall") => Opts::ListAll,
        _ => {
            println!("That's not a valid option");
            get_opt(&false)
        }
    }
}

fn add_employee(comp: &mut Company) {
    let mut name = String::new();
    println!("Enter employee name:");
    stdin()
        .read_line(&mut name)
        .expect("Employee name should be a valid UTF-8 text");
    let employee = Employee { name };

    let dept = get_dept();

    comp.add(employee, dept);
}

fn main() {
    let mut company = Company::new();

    loop {
        let opt = get_opt(&true);
        match opt {
            Opts::Add => add_employee(&mut company),
            Opts::ListByDept(dept) => company.list_by_dept(&dept),
            Opts::ListAll => company.list_all(),
        }
    }
}
