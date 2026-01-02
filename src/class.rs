use std::{cell::RefCell, collections::HashMap, fmt::Display, rc::Rc};

use crate::{
    function::UserFunction,
    interpreter::{InterpreterResult, Literal, Right},
};

#[derive(Debug, Clone)]
pub enum Object {
    Class(Class),
    Instance(Rc<RefCell<Instance>>),
}
impl PartialEq for Object {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}

impl Display for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Class(class) => write!(f, "<class {}>", class.name),
            Self::Instance(instance) => write!(f, "<instance {}>", instance.as_ref().borrow().name),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Class {
    pub name: String,
    superclass: Option<Box<Class>>,
    methods: HashMap<String, UserFunction>,
}
impl PartialEq for Class {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}

impl Display for Class {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<class {}>", self.name)
    }
}

impl Class {
    pub fn new(
        name: String,
        superclass: Option<Box<Class>>,
        methods: HashMap<String, UserFunction>,
    ) -> Self {
        Class {
            name,
            superclass,
            methods,
        }
    }
    pub fn call(&self, args: Vec<Literal>) -> InterpreterResult {
        let instance = Rc::new(RefCell::new(Instance::new(self.name.clone(), self)));
        if let Some(init) = self.methods.get("init") {
            init.bind(Rc::clone(&instance)).call(args.clone())?;
        }
        if args.len() != 0 {
            return Right::error(format!("expected {} arguments but got {}", 0, args.len()));
        }

        Ok(Literal::Object(Object::Instance(instance)))
    }
    pub fn find_method(&self, name: &str) -> Option<&UserFunction> {
        self.methods.get(name).or_else(|| match self.superclass {
            None => None,
            Some(ref superclass) => superclass.find_method(name),
        })
    }
}

#[derive(Debug, Clone)]
pub struct Instance {
    pub name: String,
    class: Box<Class>,
    fields: HashMap<String, Literal>,
}

impl Instance {
    pub fn new(name: String, class: &Class) -> Self {
        Instance {
            name,
            class: Box::new(class.clone()),
            fields: HashMap::new(),
        }
    }
    pub fn get(&self, name: &str) -> InterpreterResult {
        if let Some(value) = self.fields.get(name) {
            return Ok(value.clone());
        }

        if let Some(method) = self.class.find_method(name) {
            return Ok(Literal::Function(crate::function::Function::UserDefined(
                method.clone().bind(Rc::new(RefCell::new(self.clone()))),
            )));
        }

        Right::error(format!("Undefined property '{}'.", name.to_string()))
    }
    pub fn set(&mut self, name: &str, value: Literal) -> InterpreterResult {
        self.fields.insert(name.to_string(), value);
        Ok(Literal::Nil)
    }
}
