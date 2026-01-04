use std::{collections::HashMap, fmt::Display};
use strum_macros::EnumIter;

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Employee {
    pub name: String,
}

impl Display for Employee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[derive(Debug, EnumIter, PartialEq, Eq, Hash)]
pub enum Dept {
    HR,
    IT,
    Sells,
    Marketing,
    Finance,
}

impl Display for Dept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Dept::Finance => write!(f, "Finance"),
            Dept::HR => write!(f, "Hr"),
            Dept::IT => write!(f, "It"),
            Dept::Marketing => write!(f, "Marketing"),
            Dept::Sells => write!(f, "Sells"),
        }
    }
}

pub struct Company {
    employees: HashMap<Dept, Vec<Employee>>,
}

impl Company {
    pub fn new() -> Company {
        Company {
            employees: HashMap::new(),
        }
    }

    pub fn add(&mut self, employee: Employee, dept: Dept) {
        self.employees
            .entry(dept)
            .or_insert_with(Vec::new)
            .push(employee);

        println!("{:#?}", self.employees);
    }

    pub fn list_by_dept(&self, dept: &Dept) {
        println!("{}", dept);
        let employees = match self.employees.get(dept) {
            Some(val) => val,
            None => &Vec::<Employee>::new(),
        };

        let mut employees: Vec<&Employee> = employees.iter().collect();
        employees.sort_by(|e1, e2| e1.name.cmp(&e2.name));

        for employee in employees {
            println!("- {}", employee);
        }
    }

    pub fn list_all(&self) {
        let depts = self.employees.keys();

        for dept in depts {
            self.list_by_dept(dept);
        }
    }
}
