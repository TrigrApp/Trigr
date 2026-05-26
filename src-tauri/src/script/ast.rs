use std::{collections::HashMap, fmt::{self, Display, Formatter}};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Expr {
    Literal(Value),
    Var(String),
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    Index {
        target: Box<Expr>,
        index: Box<Expr>,
    },
    DotAccess {
        target: Box<Expr>,
        field: String,
    },
    If {
        condition: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Option<Box<Expr>>,
    },
    ForLoop {
        var_name: String,
        iterable: Box<Expr>,
        body: Box<Expr>,
    },
    Let {
        name: String,
        value: Box<Expr>,
        body: Box<Expr>,
    },
    Fn {
        params: Vec<String>,
        body: Box<Expr>,
    },
    Pipe {
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Match {
        value: Box<Expr>,
        arms: Vec<(Value, Box<Expr>)>,
        default: Option<Box<Expr>>,
    },
    Object(Vec<(String, Expr)>),
    Block(Vec<Expr>),
    List(Vec<Expr>),
}

#[derive(Debug, Clone)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    Not,
    Neg,
}

#[derive(Debug, Clone)]
pub enum Value {
    Num(f64),
    Str(String),
    Bool(bool),
    Nil,
    List(Vec<Value>),
    Map(HashMap<String, Value>),
    Fn {
        params: Vec<String>,
        body: Box<Expr>,
    },
}

impl Value {
    pub fn as_num(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            Value::Str(s) => s.parse::<f64>().ok(),
            _ => None,
        }
    }

    pub const fn as_bool(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Num(n) => *n != 0.0,
            Value::Str(s) => !s.is_empty(),
            Value::Nil => false,
            Value::Fn { .. } => true,
            _ => true,
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Value::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    write!(f, "{}", *n as i64)
                } else {
                    Display::fmt(n, f)
                }
            }
            Value::Str(s) => Display::fmt(s, f),
            Value::Bool(b) => Display::fmt(b, f),
            Value::Nil => Ok(()),
            Value::List(items) => {
                if !items.is_empty() {
                    let last_index = items.len() - 1;

                    for item in items.iter().take(last_index) {
                        Display::fmt(item, f)?;
                    }

                    Display::fmt(&items[last_index], f)
                } else {
                    Ok(())
                }
            }
            Value::Map(_) => f.write_str("[map]"),
            Value::Fn { .. } => f.write_str("[function]"),
        }
    }
}