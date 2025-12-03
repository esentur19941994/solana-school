use std::fmt::Write;

#[derive(Clone)]
pub enum OperationType {
    Addition,
    Subtraction,
    Multiplication,
}

impl OperationType {
    // Возвращаем знак операции
    pub fn get_sign(&self) -> &str {
        match self {
            OperationType::Addition => "+",
            OperationType::Subtraction => "-",
            OperationType::Multiplication => "*",
        }
    }

    // Выполняем операцию с защитой от переполнения
    pub fn perform(&self, x: i64, y: i64) -> Option<i64> {
        match self {
            OperationType::Addition => x.checked_add(y),
            OperationType::Subtraction => x.checked_sub(y),
            OperationType::Multiplication => x.checked_mul(y),
        }
    }
}

#[derive(Clone)]
pub struct Operation {
    pub first_num: i64,
    pub second_num: i64,
    pub operation_type: OperationType,
}

impl Operation {
    pub fn new(first_num: i64, second_num: i64, operation_type: OperationType) -> Self {
        Self {
            first_num,
            second_num,
            operation_type,
        }
    }
}

pub struct Calculator {
    pub history: Vec<Operation>,
}

impl Calculator {
    // Пустой калькулятор
    pub fn new() -> Self {
        Self { history: Vec::new() }
    }

    // Сложение с записью в историю при успехе
    pub fn addition(&mut self, x: i64, y: i64) -> Option<i64> {
        let op = Operation::new(x, y, OperationType::Addition);
        if let Some(r) = op.operation_type.perform(x, y) {
            self.history.push(op);
            Some(r)
        } else {
            None
        }
    }

    // Вычитание с записью в историю при успехе
    pub fn subtraction(&mut self, x: i64, y: i64) -> Option<i64> {
        let op = Operation::new(x, y, OperationType::Subtraction);
        if let Some(r) = op.operation_type.perform(x, y) {
            self.history.push(op);
            Some(r)
        } else {
            None
        }
    }

    // Умножение с записью в историю при успехе
    pub fn multiplication(&mut self, x: i64, y: i64) -> Option<i64> {
        let op = Operation::new(x, y, OperationType::Multiplication);
        if let Some(r) = op.operation_type.perform(x, y) {
            self.history.push(op);
            Some(r)
        } else {
            None
        }
    }

    // Форматируем историю: "index: a op b = res\n"
    pub fn show_history(&self) -> String {
        let mut out = String::new();
        for (i, op) in self.history.iter().enumerate() {
            // История содержит только успешные операции, так что unwrap безопасен
            let res = op
                .operation_type
                .perform(op.first_num, op.second_num)
                .expect("history must contain only successful operations");
            let _ = writeln!(
                out,
                "{}: {} {} {} = {}",
                i,
                op.first_num,
                op.operation_type.get_sign(),
                op.second_num,
                res
            );
        }
        out
    }

    // Повторить операцию по индексу (и добавить повтор в историю)
    pub fn repeat(&mut self, operation_index: usize) -> Option<i64> {
        let op = self.history.get(operation_index)?.clone();
        let res = op.operation_type.perform(op.first_num, op.second_num)?;
        // Добавляем повтор в историю
        self.history.push(op);
        Some(res)
    }

    // Очистить историю
    pub fn clear_history(&mut self) {
        self.history.clear();
    }
}
