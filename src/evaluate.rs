use std::collections::VecDeque;
use crate::N;
use crate::parser::{Command, Ast};

#[derive(Debug, PartialEq, Eq)]
enum Value {
    N(N),
    ES(VecDeque<Command>),
}

#[derive(Debug)]
pub enum RuntimeError {
    NotEnoughValues,
    OperandIsNotANumber,
    OperandIsNotExecutableSequence,
    DevideByZero,
    NgetIsOnlyNumbers,
}

struct Postfix {
    stack: VecDeque<Value>,
}

impl Postfix {
    // push, popは外部用

    fn new(args: VecDeque<Value>) -> Self {
        Postfix {
            stack: args,
        }
    }

    fn push(&mut self, c: Command) {
        match c {
            Command::N(n) => self.stack.push_back(Value::N(n)),
            Command::ES(commands) => self.stack.push_back(Value::ES(commands)),
            _ => panic!("Only N and ES commands can be pushed to the stack"),
        }
    }

    fn pushv(&mut self, v: Value) {
        self.stack.push_back(v);
    }

    fn popv(&mut self) -> Result<Value, RuntimeError> {
        self.check_operands(1)?;
        
        // check_operandsでスタックに値があることは保証されているのでunwrapしても安全
        Ok(self.stack.pop_back().unwrap())
    }

    fn popn(&mut self) -> Result<N, RuntimeError> {
        self.check_operands(1)?;
        
        // check_operandsでスタックに値があることは保証されているのでunwrapしても安全
        match self.stack.pop_back().unwrap() {
            Value::N(n) => Ok(n),
            _ => Err(RuntimeError::OperandIsNotANumber),
        }
    }
    
    fn pop_es(&mut self) -> Result<VecDeque<Command>, RuntimeError> {
        self.check_operands(1)?;
        
        // check_operandsでスタックに値があることは保証されているのでunwrapしても安全
        match self.stack.pop_back().unwrap() {
            Value::ES(commands) => Ok(commands),
            _ => Err(RuntimeError::OperandIsNotExecutableSequence),
        }
    }

    fn check_operands(&self, n: usize) -> Result<(), RuntimeError> {
        if self.stack.len() < n {
            Err(RuntimeError::NotEnoughValues)
        } else {
            Ok(())
        }
    }
    
    fn add(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(2)?;
        let v1 = self.popn()?;
        let v2 = self.popn()?;

        self.pushv(Value::N(v2 + v1));
        Ok(())
    }

    fn sub(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(2)?;
        let v1 = self.popn()?;
        let v2 = self.popn()?;

        self.pushv(Value::N(v2 - v1));
        Ok(())
    }

    fn mul(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(2)?;
        let v1 = self.popn()?;
        let v2 = self.popn()?;

        self.pushv(Value::N(v2 * v1));
        Ok(())
    }

    fn div(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(2)?;
        let v1 = self.popn()?;
        let v2 = self.popn()?;

        if v1 == 0 {
            return Err(RuntimeError::DevideByZero);
        }

        self.pushv(Value::N(v2 / v1));
        Ok(())
    }

    fn rem(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(2)?;
        let v1 = self.popn()?;
        let v2 = self.popn()?;

        if v1 == 0 {
            return Err(RuntimeError::DevideByZero);
        }

        self.pushv(Value::N(v2 % v1));
        Ok(())
    }

    fn lt(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(2)?;
        let v1 = self.popn()?;
        let v2 = self.popn()?;

        self.pushv(Value::N((v2 < v1) as N));
        Ok(())
    }

    fn gt(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(2)?;
        let v1 = self.popn()?;
        let v2 = self.popn()?;

        self.pushv(Value::N((v2 > v1) as N));
        Ok(())
    }

    fn eq(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(2)?;
        let v1 = self.popn()?;
        let v2 = self.popn()?;

        self.pushv(Value::N((v2 == v1) as N));
        Ok(())
    }

    fn pop(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(1)?;
        self.stack.pop_back();

        Ok(())
    }

    fn swap(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(2)?;
        let v1 = self.popv()?;
        let v2 = self.popv()?;

        self.pushv(v1);
        self.pushv(v2);

        Ok(())
    }

    fn sel(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(3)?;
        let v1 = self.popv()?;
        let v2 = self.popv()?;

        let condition = self.popn()?;

        if condition != 0 {
            self.pushv(v2);
        } else {
            self.pushv(v1);
        }

        Ok(())
    }

    fn nget(&mut self) -> Result<(), RuntimeError> {
        self.check_operands(1)?;
        let n = self.popn()?;

        if n == 0 || n as usize > self.stack.len() {
            return Err(RuntimeError::NotEnoughValues);
        }

        let v = self.stack.get(self.stack.len() - n as usize).unwrap();

        match v {
            Value:: N(n) => {
                self.pushv(Value::N(*n));
                Ok(())
            }
            Value::ES(_) => {
                Err(RuntimeError::NgetIsOnlyNumbers)
            }
        }
    }

    fn exec(&mut self) -> Result<VecDeque<Command>, RuntimeError> {
        self.check_operands(1)?;

        let v1 = self.pop_es()?;

        Ok(v1)
    }
}

pub fn evaluate(ast: Ast, args: impl Iterator<Item = N>) -> Result<N, RuntimeError> {
    // frontが底
    let mut stack = VecDeque::<Value>::new();
    let mut commands = ast.commands;

    for arg in args.take(ast.argc as usize) {
        stack.push_front(Value::N(arg));
    }

    let mut postfix = Postfix::new(stack);

    while let Some(command) = commands.pop_front() {
        match command {
            Command::N(_) => postfix.push(command),
            Command::Add => postfix.add()?,
            Command::Sub => postfix.sub()?,
            Command::Mul => postfix.mul()?,
            Command::Div => postfix.div()?,
            Command::Rem => postfix.rem()?,
            Command::Lt => postfix.lt()?,
            Command::Gt => postfix.gt()?,
            Command::Eq => postfix.eq()?,
            Command::Pop => postfix.pop()?,
            Command::Swap => postfix.swap()?,
            Command::Sel => postfix.sel()?,
            Command::Nget => postfix.nget()?,
            Command::Exec => {
                let es = postfix.exec()?;
                // あってる?
                commands = es.into_iter().chain(commands).collect();
            }
            Command::ES(es) => {
                postfix.push(Command::ES(es));
            }
        }
        dbg!("Stack: {:?}", &postfix.stack);
    }

    let result = postfix.popn()?;

    return Ok(result); // Placeholder
}