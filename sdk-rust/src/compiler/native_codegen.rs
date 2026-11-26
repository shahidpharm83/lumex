use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{
    numeric_cast_target, BinaryOperator, Expression, Function as LumexFunction, Program, Statement,
    Type, UnaryOperator,
};

pub(super) struct NativeArtifact {
    pub bytes: Vec<u8>,
    pub target_triple: String,
}

#[derive(Clone, Debug)]
struct FunctionSig {
    parameter_types: Vec<Type>,
    return_type: Type,
}

struct LoopLabels {
    break_label: String,
    continue_label: String,
}

struct Codegen<'a> {
    _program: &'a Program,
    function: &'a LumexFunction,
    functions: &'a HashMap<String, FunctionSig>,
    _target_triple: String,
    _data_layout: String,
    temp_counter: usize,
    block_counter: usize,
    _string_counter: usize,
    locals: HashMap<String, (Type, String)>,
    current_block: String,
    block_instructions: HashMap<String, Vec<String>>,
    block_terminated: HashMap<String, bool>,
    loops: Vec<LoopLabels>,
    globals: Vec<String>,
    _string_globals: HashMap<String, String>,
}

pub(super) fn compile(program: &Program, target: &str) -> Result<NativeArtifact, String> {
    if program.functions.is_empty() {
        return Err("native code generation requires at least one function".to_string());
    }

    let target_triple = parse_target(target)?;
    let data_layout = data_layout_for(&target_triple).ok_or_else(|| {
        format!(
            "LLVM backend does not currently support target '{}': unsupported target layout",
            target_triple
        )
    })?;

    let mut functions = HashMap::with_capacity(program.functions.len());
    for function in &program.functions {
        let mut parameter_types = Vec::with_capacity(function.params.len());
        for parameter in &function.params {
            llvm_type(parameter.ty).map_err(|_| {
                unsupported(
                    function,
                    format!("parameter '{}' has unsupported type", parameter.name),
                )
            })?;
            parameter_types.push(parameter.ty);
        }
        if function.return_type != Type::Void {
            llvm_type(function.return_type).map_err(|_| {
                unsupported(
                    function,
                    "return type is not a supported primitive".to_string(),
                )
            })?;
        }
        functions.insert(
            function.name.clone(),
            FunctionSig {
                parameter_types,
                return_type: function.return_type,
            },
        );
    }

    let mut module = String::new();
    writeln!(module, "; ModuleID = 'lumex'").unwrap();
    writeln!(module, "source_filename = \"lumex\"").unwrap();
    writeln!(module, "target datalayout = \"{}\"", data_layout).unwrap();
    writeln!(module, "target triple = \"{}\"", target_triple).unwrap();
    writeln!(module).unwrap();

    let mut bodies = String::new();
    let mut all_globals = Vec::new();
    for function in &program.functions {
        let mut cg = Codegen::new(program, function, &functions, &target_triple, &data_layout);
        let body = cg.emit_function()?;
        all_globals.extend(cg.globals);
        bodies.push_str(&body);
        bodies.push('\n');
    }

    for global in all_globals {
        module.push_str(&global);
        if !global.ends_with('\n') {
            module.push('\n');
        }
    }
    if !module.ends_with("\n\n") {
        module.push('\n');
    }
    module.push_str(&bodies);

    let bytes = emit_object(&module, &target_triple)?;
    Ok(NativeArtifact {
        bytes,
        target_triple,
    })
}

fn parse_target(target: &str) -> Result<String, String> {
    match target.trim().to_ascii_lowercase().as_str() {
        "" | "test" | "native" => Ok(default_target_triple()),
        "windows" => Ok("x86_64-pc-windows-msvc".to_string()),
        "linux" => Ok("x86_64-unknown-linux-gnu".to_string()),
        "macos" | "darwin" => Ok(if cfg!(target_arch = "aarch64") {
            "aarch64-apple-darwin".to_string()
        } else {
            "x86_64-apple-darwin".to_string()
        }),
        "ios" => Ok("aarch64-apple-ios".to_string()),
        "android" => Ok("aarch64-linux-android".to_string()),
        "web (wasm)" | "web" | "wasm" => Ok("wasm32-unknown-unknown".to_string()),
        "embedded/iot" | "embedded" => Ok("thumbv7em-none-eabihf".to_string()),
        "harmonyos" => Ok("aarch64-unknown-linux-ohos".to_string()),
        other => {
            if other.contains('-') || other.contains('.') {
                Ok(target.trim().to_string())
            } else {
                Err(format!("invalid native target '{target}'"))
            }
        }
    }
}

fn default_target_triple() -> String {
    if cfg!(all(target_arch = "x86_64", target_os = "windows", target_env = "msvc")) {
        "x86_64-pc-windows-msvc".to_string()
    } else if cfg!(all(target_arch = "x86_64", target_os = "windows", target_env = "gnu")) {
        "x86_64-pc-windows-gnu".to_string()
    } else if cfg!(all(target_arch = "aarch64", target_os = "macos")) {
        "aarch64-apple-darwin".to_string()
    } else if cfg!(all(target_arch = "x86_64", target_os = "macos")) {
        "x86_64-apple-darwin".to_string()
    } else if cfg!(all(target_arch = "x86_64", target_os = "linux")) {
        "x86_64-unknown-linux-gnu".to_string()
    } else if cfg!(all(target_arch = "aarch64", target_os = "linux")) {
        "aarch64-unknown-linux-gnu".to_string()
    } else {
        "x86_64-pc-windows-msvc".to_string()
    }
}

fn data_layout_for(triple: &str) -> Option<&'static str> {
    match triple {
        "x86_64-pc-windows-msvc" => Some("e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"),
        "x86_64-pc-windows-gnu" => Some("e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"),
        "x86_64-unknown-linux-gnu" => Some("e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"),
        "x86_64-apple-darwin" => Some("e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"),
        "aarch64-apple-darwin" => Some("e-m:o-i64:64-i128:128-n32:64-S128-Fn32"),
        "aarch64-apple-ios" => Some("e-m:o-i64:64-i128:128-n32:64-S128-Fn32"),
        "aarch64-linux-android" => Some("e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"),
        "aarch64-unknown-linux-ohos" => Some("e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"),
        "wasm32-unknown-unknown" => Some("e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"),
        "thumbv7em-none-eabihf" => Some("e-m:e-p:32:32-Fi8-i64:64-v128:64:128-a:0:32-n32-S64"),
        _ => None,
    }
}

fn unsupported(function: &LumexFunction, reason: String) -> String {
    format!(
        "native backend does not yet support function '{}' at line {}: {reason}",
        function.name, function.span.line
    )
}
impl<'a> Codegen<'a> {
    fn new(
        program: &'a Program,
        function: &'a LumexFunction,
        functions: &'a HashMap<String, FunctionSig>,
        target_triple: &str,
        data_layout: &str,
    ) -> Self {
        let mut block_instructions = HashMap::new();
        let mut block_terminated = HashMap::new();
        block_instructions.insert("entry".to_string(), Vec::new());
        block_terminated.insert("entry".to_string(), false);
        Self {
            _program: program,
            function,
            functions,
            _target_triple: target_triple.to_string(),
            _data_layout: data_layout.to_string(),
            temp_counter: 0,
            block_counter: 0,
            _string_counter: 0,
            locals: HashMap::new(),
            current_block: "entry".to_string(),
            block_instructions,
            block_terminated,
            loops: Vec::new(),
            globals: Vec::new(),
            _string_globals: HashMap::new(),
        }
    }

    fn emit_function(&mut self) -> Result<String, String> {
        let mut params_ir = Vec::new();
        let mut param_names = Vec::new();
        for (i, param) in self.function.params.iter().enumerate() {
            let ty = llvm_type(param.ty).map_err(|_| {
                unsupported(self.function, format!("unsupported parameter type '{}'", param.name))
            })?;
            let name = format!("%arg{}", i);
            params_ir.push(format!("{} {}", ty, name));
            param_names.push((param.name.clone(), param.ty, name));
        }

        let ret_ty = if self.function.return_type == Type::Void {
            "void".to_string()
        } else {
            llvm_type(self.function.return_type).map_err(|_| {
                unsupported(self.function, "unsupported return type".to_string())
            })?.to_string()
        };

        // Allocate locals for params in entry block
        for (name, ty, arg_name) in param_names {
            let alloca = self.fresh_temp();
            let ty_ir = llvm_type(ty).unwrap();
            self.emit_instr(format!("{} = alloca {}, align {}", alloca, ty_ir, align_of(ty)));
            let store_val = self.coerce_to_type(arg_name, ty, ty)?;
            self.emit_instr(format!("store {} {}, ptr {}, align {}", ty_ir, store_val, alloca, align_of(ty)));
            self.locals.insert(name, (ty, alloca));
        }

        let body_terminated = self.emit_statements(&self.function.body.clone())?;
        if !body_terminated {
            if self.function.return_type == Type::Void {
                self.emit_terminator("ret void".to_string());
            } else {
                return Err(unsupported(
                    self.function,
                    "non-void function must end with a return".to_string(),
                ));
            }
        }

        let mut fn_ir = String::new();
        let linkage = "define ";
        write!(
            fn_ir,
            "{}{} @{}({}) {{\n",
            linkage,
            ret_ty,
            sanitize_symbol(&self.function.name),
            params_ir.join(", ")
        )
        .unwrap();

        // Emit blocks in insertion order: entry first, then others
        let mut block_order = vec!["entry".to_string()];
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        seen.insert("entry".to_string());
        // collect in deterministic order by block_counter from names
        let mut rest: Vec<String> = self.block_instructions.keys().filter(|k| k.as_str() != "entry").cloned().collect();
        rest.sort_by_key(|b| block_sort_key(b));
        for b in rest {
            if seen.insert(b.clone()) { block_order.push(b); }
        }

        for block in block_order {
            let Some(instrs) = self.block_instructions.get(&block) else { continue; };
            writeln!(fn_ir, "{}:", block).unwrap();
            for instr in instrs {
                writeln!(fn_ir, "  {}", instr).unwrap();
            }
            if !self.block_terminated.get(&block).copied().unwrap_or(false) {
                // Should not happen, but guard
                if self.function.return_type == Type::Void {
                    writeln!(fn_ir, "  ret void").unwrap();
                } else {
                    writeln!(fn_ir, "  unreachable").unwrap();
                }
            }
        }
        fn_ir.push_str("}\n");
        Ok(fn_ir)
    }

    fn fresh_temp(&mut self) -> String {
        let name = format!("%t{}", self.temp_counter);
        self.temp_counter += 1;
        name
    }

    fn fresh_block(&mut self, prefix: &str) -> String {
        let name = format!("{}.{}", prefix, self.block_counter);
        self.block_counter += 1;
        self.block_instructions.insert(name.clone(), Vec::new());
        self.block_terminated.insert(name.clone(), false);
        name
    }

    fn emit_instr(&mut self, instr: String) {
        if self.block_terminated.get(&self.current_block).copied().unwrap_or(true) {
            return;
        }
        self.block_instructions.entry(self.current_block.clone()).or_default().push(instr);
    }

    fn emit_terminator(&mut self, instr: String) {
        if self.block_terminated.get(&self.current_block).copied().unwrap_or(true) {
            return;
        }
        self.block_instructions.entry(self.current_block.clone()).or_default().push(instr);
        self.block_terminated.insert(self.current_block.clone(), true);
    }

    fn set_block(&mut self, block: String) {
        self.current_block = block;
    }

    fn is_terminated(&self) -> bool {
        self.block_terminated.get(&self.current_block).copied().unwrap_or(true)
    }
}
impl<'a> Codegen<'a> {
    fn emit_statements(&mut self, statements: &[Statement]) -> Result<bool, String> {
        for (index, statement) in statements.iter().enumerate() {
            if self.is_terminated() {
                return Ok(true);
            }
            match statement {
                Statement::Let { name, declared_type, initializer, .. } => {
                    if self.locals.contains_key(name) {
                        return Err(unsupported(self.function, format!("shadowing local '{name}' is not yet lowered")));
                    }
                    let (val, ty) = self.emit_expression(initializer, *declared_type)?;
                    let var_ty = declared_type.unwrap_or(ty);
                    let coerced = self.coerce_to_type(val, ty, var_ty)?;
                    let ty_ir = llvm_type(var_ty).map_err(|_| unsupported(self.function, "unsupported local type".to_string()))?;
                    let alloca = self.fresh_temp();
                    self.emit_instr(format!("{} = alloca {}, align {}", alloca, ty_ir, align_of(var_ty)));
                    self.emit_instr(format!("store {} {}, ptr {}, align {}", ty_ir, coerced, alloca, align_of(var_ty)));
                    self.locals.insert(name.clone(), (var_ty, alloca));
                }
                Statement::Assign { name, value, .. } => {
                    let Some((var_ty, ptr)) = self.locals.get(name).cloned() else {
                        return Err(unsupported(self.function, format!("assignment to '{name}' is not supported")));
                    };
                    let (val, ty) = self.emit_expression(value, Some(var_ty))?;
                    let coerced = self.coerce_to_type(val, ty, var_ty)?;
                    let ty_ir = llvm_type(var_ty).unwrap();
                    self.emit_instr(format!("store {} {}, ptr {}, align {}", ty_ir, coerced, ptr, align_of(var_ty)));
                }
                Statement::Return { value, .. } => {
                    if index + 1 != statements.len() {
                        return Err(unsupported(self.function, "statements after a return are not supported".to_string()));
                    }
                    if let Some(expr) = value {
                        if self.function.return_type == Type::Void {
                            return Err(unsupported(self.function, "return value in void function".to_string()));
                        }
                        let (val, ty) = self.emit_expression(expr, Some(self.function.return_type))?;
                        let coerced = self.coerce_to_type(val, ty, self.function.return_type)?;
                        let ty_ir = llvm_type(self.function.return_type).unwrap();
                        self.emit_terminator(format!("ret {} {}", ty_ir, coerced));
                    } else {
                        if self.function.return_type != Type::Void {
                            return Err(unsupported(self.function, "missing return value".to_string()));
                        }
                        self.emit_terminator("ret void".to_string());
                    }
                    return Ok(true);
                }
                Statement::If { condition, then_branch, else_branch, .. } => {
                    let (cond_val, cond_ty) = self.emit_expression(condition, Some(Type::Bool))?;
                    let cond = self.coerce_to_bool(cond_val, cond_ty)?;
                    let then_block = self.fresh_block("if.then");
                    let else_block = self.fresh_block("if.else");
                    let needs_merge = !definitely_terminates(then_branch) || !definitely_terminates(else_branch);
                    let merge_block = if needs_merge { Some(self.fresh_block("if.merge")) } else { None };

                    self.emit_terminator(format!("br i1 {}, label %{}, label %{}", cond, then_block, else_block));

                    self.set_block(then_block.clone());
                    let then_terminated = self.emit_statements(then_branch)?;
                    if !then_terminated {
                        if let Some(ref mb) = merge_block {
                            self.emit_terminator(format!("br label %{}", mb));
                        } else if self.function.return_type == Type::Void {
                            self.emit_terminator("ret void".to_string());
                        }
                    }

                    self.set_block(else_block.clone());
                    let else_terminated = self.emit_statements(else_branch)?;
                    if !else_terminated {
                        if let Some(ref mb) = merge_block {
                            self.emit_terminator(format!("br label %{}", mb));
                        } else if self.function.return_type == Type::Void {
                            self.emit_terminator("ret void".to_string());
                        }
                    }

                    if let Some(mb) = merge_block {
                        if self.block_instructions.get(&mb).is_some() {
                            // only switch if merge is reachable; if not, it's dead
                            let merge_reachable = !then_terminated || !else_terminated;
                            if merge_reachable {
                                self.set_block(mb);
                            } else {
                                // both terminated, mark merge as terminated dummy
                                self.block_terminated.insert(mb.clone(), true);
                                return Ok(true);
                            }
                        }
                    } else {
                        return Ok(true);
                    }
                }
                Statement::While { condition, body, .. } => {
                    self.emit_while(condition, body)?;
                }
                Statement::Break { .. } => {
                    let Some(loop_ctx) = self.loops.last() else {
                        return Err(unsupported(self.function, "'break' has no active native loop".to_string()));
                    };
                    let target = loop_ctx.break_label.clone();
                    self.emit_terminator(format!("br label %{}", target));
                    return Ok(true);
                }
                Statement::Continue { .. } => {
                    let Some(loop_ctx) = self.loops.last() else {
                        return Err(unsupported(self.function, "'continue' has no active native loop".to_string()));
                    };
                    let target = loop_ctx.continue_label.clone();
                    self.emit_terminator(format!("br label %{}", target));
                    return Ok(true);
                }
                Statement::For { name, start, end, body, .. } => {
                    self.emit_for(name, start, end, body)?;
                }
                Statement::ForEach { .. } => {
                    return Err(unsupported(self.function, "collection loops are not yet lowered".to_string()));
                }
                Statement::Expression(expression @ Expression::Call { .. }) => {
                    self.emit_call(expression, None)?;
                }
                _ => {
                    return Err(unsupported(self.function, "pattern matching and non-call expression statements are not yet lowered".to_string()));
                }
            }
        }
        Ok(false)
    }
}
impl<'a> Codegen<'a> {
    fn emit_while(&mut self, condition: &Expression, body: &[Statement]) -> Result<(), String> {
        let cond_block = self.fresh_block("while.cond");
        let body_block = self.fresh_block("while.body");
        let exit_block = self.fresh_block("while.exit");

        self.emit_terminator(format!("br label %{}", cond_block));

        self.set_block(cond_block.clone());
        let (cond_val, cond_ty) = self.emit_expression(condition, Some(Type::Bool))?;
        let cond = self.coerce_to_bool(cond_val, cond_ty)?;
        self.emit_terminator(format!("br i1 {}, label %{}, label %{}", cond, body_block, exit_block));

        self.set_block(body_block.clone());
        self.loops.push(LoopLabels { break_label: exit_block.clone(), continue_label: cond_block.clone() });
        let body_terminated = self.emit_statements(body)?;
        self.loops.pop();
        if !body_terminated {
            self.emit_terminator(format!("br label %{}", cond_block));
        }

        self.set_block(exit_block);
        Ok(())
    }

    fn emit_for(&mut self, name: &str, start: &Expression, end: &Expression, body: &[Statement]) -> Result<(), String> {
        if self.locals.contains_key(name) {
            return Err(unsupported(self.function, format!("shadowing loop variable '{name}' is not yet lowered")));
        }
        let (start_val, start_ty) = self.emit_expression(start, None)?;
        if !start_ty.is_integer() {
            return Err(unsupported(self.function, "range bounds must have an integer type".to_string()));
        }
        let (end_val, end_ty) = self.emit_expression(end, Some(start_ty))?;
        if end_ty != start_ty {
            return Err(unsupported(self.function, "range bounds have different integer types".to_string()));
        }

        let ty_ir = llvm_type(start_ty).unwrap();
        let iter_alloca = self.fresh_temp();
        self.emit_instr(format!("{} = alloca {}, align {}", iter_alloca, ty_ir, align_of(start_ty)));
        let coerced_start = self.coerce_to_type(start_val, start_ty, start_ty)?;
        self.emit_instr(format!("store {} {}, ptr {}, align {}", ty_ir, coerced_start, iter_alloca, align_of(start_ty)));
        // Loop var visible in body; we track as local pointing to alloca
        let prev = self.locals.insert(name.to_string(), (start_ty, iter_alloca.clone()));

        let cond_block = self.fresh_block("for.cond");
        let body_block = self.fresh_block("for.body");
        let inc_block = self.fresh_block("for.inc");
        let exit_block = self.fresh_block("for.exit");

        self.emit_terminator(format!("br label %{}", cond_block));

        self.set_block(cond_block.clone());
        let cur = self.fresh_temp();
        self.emit_instr(format!("{} = load {}, ptr {}, align {}", cur, ty_ir, iter_alloca, align_of(start_ty)));
        let cmp = self.fresh_temp();
        let pred = if start_ty.is_signed_integer() { "icmp slt" } else { "icmp ult" };
        let coerced_end = self.coerce_to_type(end_val, end_ty, start_ty)?;
        self.emit_instr(format!("{} = {} {} {}, {}", cmp, pred, ty_ir, cur, coerced_end));
        self.emit_terminator(format!("br i1 {}, label %{}, label %{}", cmp, body_block, exit_block));

        self.set_block(body_block.clone());
        self.loops.push(LoopLabels { break_label: exit_block.clone(), continue_label: inc_block.clone() });
        let body_terminated = self.emit_statements(body)?;
        self.loops.pop();
        if !body_terminated {
            self.emit_terminator(format!("br label %{}", inc_block));
        }

        self.set_block(inc_block.clone());
        self.emit_for_increment(name, start_ty)?;
        self.emit_terminator(format!("br label %{}", cond_block));

        self.set_block(exit_block);
        // restore previous binding (should be none in well-typed programs; reject shadowing earlier)
        if let Some(prev_binding) = prev {
            self.locals.insert(name.to_string(), prev_binding);
        } else {
            self.locals.remove(name);
        }
        Ok(())
    }

    fn emit_for_increment(&mut self, name: &str, ty: Type) -> Result<(), String> {
        let Some((var_ty, ptr)) = self.locals.get(name).cloned() else {
            return Err(unsupported(self.function, format!("loop iteration value '{name}' is unavailable")));
        };
        if var_ty != ty || !ty.is_integer() {
            return Err(unsupported(self.function, format!("loop iteration value '{name}' has invalid type")));
        }
        let ty_ir = llvm_type(ty).unwrap();
        let cur = self.fresh_temp();
        self.emit_instr(format!("{} = load {}, ptr {}, align {}", cur, ty_ir, ptr, align_of(ty)));
        let (next, overflowed) = self.emit_checked_add(cur, "1".to_string(), ty, false)?;
        self.emit_overflow_trap(overflowed, "INTEGER_OVERFLOW")?;
        self.emit_instr(format!("store {} {}, ptr {}, align {}", ty_ir, next, ptr, align_of(ty)));
        Ok(())
    }
}
impl<'a> Codegen<'a> {
    fn emit_expression(&mut self, expression: &Expression, expected: Option<Type>) -> Result<(String, Type), String> {
        match expression {
            Expression::Integer(value, _) => {
                let ty = match expected {
                    Some(ty) if ty.is_integer() => ty,
                    Some(_) => return Err(unsupported(self.function, "integer literal has a non-integer native type".to_string())),
                    None => if i32::try_from(*value).is_ok() { Type::I32 } else { Type::I64 },
                };
                if !super::integer_fits(*value, ty) {
                    return Err(unsupported(self.function, format!("integer literal does not fit {}", ty.display())));
                }
                let val = format_i128(*value, ty);
                Ok((val, ty))
            }
            Expression::Float(value, _) => {
                let ty = match expected {
                    Some(Type::F32) => Type::F32,
                    Some(Type::F64) | None => Type::F64,
                    Some(_) => return Err(unsupported(self.function, "floating-point literal has a non-float native type".to_string())),
                };
                if ty == Type::F32 {
                    let v = *value as f32;
                    if !v.is_finite() { return Err(unsupported(self.function, "floating-point literal is outside lx_f32".to_string())); }
                    Ok((format_float_f32(v), Type::F32))
                } else {
                    if !value.is_finite() { return Err(unsupported(self.function, "floating-point literal is not finite".to_string())); }
                    Ok((format_float_f64(*value), Type::F64))
                }
            }
            Expression::Boolean(value, _) => {
                if expected.is_some_and(|t| t != Type::Bool) {
                    return Err(unsupported(self.function, "boolean literal has a non-boolean native type".to_string()));
                }
                Ok((if *value { "1".to_string() } else { "0".to_string() }, Type::Bool))
            }
            Expression::Variable(name, _) => {
                let Some((ty, ptr)) = self.locals.get(name).cloned() else {
                    return Err(unsupported(self.function, format!("variable '{name}' is not available in native code")));
                };
                if expected.is_some_and(|e| e != ty) {
                    return Err(unsupported(self.function, "native value type mismatch".to_string()));
                }
                let ty_ir = llvm_type(ty).unwrap();
                let tmp = self.fresh_temp();
                self.emit_instr(format!("{} = load {}, ptr {}, align {}", tmp, ty_ir, ptr, align_of(ty)));
                Ok((tmp, ty))
            }
            Expression::Unary { operator, operand, .. } => {
                match operator {
                    UnaryOperator::Not => {
                        let (val, ty) = self.emit_expression(operand, Some(Type::Bool))?;
                        if ty != Type::Bool { return Err(unsupported(self.function, "logical not requires boolean".to_string())); }
                        let b = self.coerce_to_bool(val, ty)?;
                        let tmp = self.fresh_temp();
                        self.emit_instr(format!("{} = xor i1 {}, true", tmp, b));
                        Ok((tmp, Type::Bool))
                    }
                    UnaryOperator::Negate => {
                        let exp = expected.filter(|t| t.is_signed_integer() || matches!(t, Type::F32 | Type::F64));
                        let (val, ty) = self.emit_expression(operand, exp)?;
                        if ty.is_signed_integer() {
                            let ty_ir = llvm_type(ty).unwrap();
                            let min_val = match ty { Type::I32 => i32::MIN as i128, Type::I64 => i64::MIN as i128, _ => 0 };
                            let is_min = self.fresh_temp();
                            self.emit_instr(format!("{} = icmp eq {} {}, {}", is_min, ty_ir, val, format_i128(min_val, ty)));
                            self.emit_overflow_trap(is_min, "INTEGER_OVERFLOW")?;
                            let tmp = self.fresh_temp();
                            self.emit_instr(format!("{} = sub {} 0, {}", tmp, ty_ir, val));
                            Ok((tmp, ty))
                        } else if matches!(ty, Type::F32 | Type::F64) {
                            let ty_ir = llvm_type(ty).unwrap();
                            let tmp = self.fresh_temp();
                            self.emit_instr(format!("{} = fneg {} {}", tmp, ty_ir, val));
                            Ok((tmp, ty))
                        } else {
                            Err(unsupported(self.function, "only signed integers and floats can be negated".to_string()))
                        }
                    }
                }
            }
            Expression::Binary { left, operator, right, .. } => {
                if matches!(operator, BinaryOperator::And | BinaryOperator::Or) {
                    return self.emit_short_circuit(left, *operator, right);
                }
                let left_expected = match operator {
                    BinaryOperator::Add | BinaryOperator::Subtract | BinaryOperator::Multiply | BinaryOperator::Divide | BinaryOperator::Remainder => {
                        expected.filter(|t| t.is_number())
                    }
                    _ => None,
                };
                let (l, lt) = self.emit_expression(left, left_expected)?;
                let (r, rt) = self.emit_expression(right, Some(lt))?;
                if lt != rt { return Err(unsupported(self.function, "binary operands have different native types".to_string())); }
                self.emit_binary(l, *operator, r, lt)
            }
            Expression::Call { .. } => {
                let result = self.emit_call(expression, expected)?;
                result.ok_or_else(|| unsupported(self.function, "void function calls cannot be used as values".to_string()))
            }
            _ => Err(unsupported(self.function, "only integer, boolean, float, variable, unary, binary, and user-function call expressions are currently lowered".to_string())),
        }
    }
}
impl<'a> Codegen<'a> {
    fn emit_short_circuit(&mut self, left: &Expression, operator: BinaryOperator, right: &Expression) -> Result<(String, Type), String> {
        let (lval, lty) = self.emit_expression(left, Some(Type::Bool))?;
        if lty != Type::Bool { return Err(unsupported(self.function, "logical operator requires boolean operands".to_string())); }
        let lbool = self.coerce_to_bool(lval, lty)?;

        let rhs_block = self.fresh_block(if matches!(operator, BinaryOperator::And) { "and.rhs" } else { "or.rhs" });
        let merge_block = self.fresh_block(if matches!(operator, BinaryOperator::And) { "and.merge" } else { "or.merge" });
        let result_ptr = self.fresh_temp();
        self.emit_instr(format!("{} = alloca i1, align 1", result_ptr));

        match operator {
            BinaryOperator::And => {
                self.emit_instr(format!("store i1 false, ptr {}, align 1", result_ptr));
                self.emit_terminator(format!("br i1 {}, label %{}, label %{}", lbool, rhs_block, merge_block));
            }
            BinaryOperator::Or => {
                self.emit_instr(format!("store i1 true, ptr {}, align 1", result_ptr));
                self.emit_terminator(format!("br i1 {}, label %{}, label %{}", lbool, merge_block, rhs_block));
            }
            _ => return Err(unsupported(self.function, "expected a short-circuit logical operator".to_string())),
        }

        self.set_block(rhs_block.clone());
        let (rval, rty) = self.emit_expression(right, Some(Type::Bool))?;
        if rty != Type::Bool { return Err(unsupported(self.function, "logical operator requires boolean operands".to_string())); }
        let rbool = self.coerce_to_bool(rval, rty)?;
        self.emit_instr(format!("store i1 {}, ptr {}, align 1", rbool, result_ptr));
        self.emit_terminator(format!("br label %{}", merge_block));

        self.set_block(merge_block);
        let out = self.fresh_temp();
        self.emit_instr(format!("{} = load i1, ptr {}, align 1", out, result_ptr));
        Ok((out, Type::Bool))
    }

    fn coerce_to_bool(&mut self, val: String, ty: Type) -> Result<String, String> {
        if ty == Type::Bool {
            // If it's already i1-like in our representation (we use i1 for bools), pass through.
            // But we represent bools as i1 values; ensure consistency.
            return Ok(val);
        }
        Err(unsupported(self.function, "expected boolean condition".to_string()))
    }

    fn coerce_to_type(&mut self, val: String, from: Type, to: Type) -> Result<String, String> {
        if from == to { return Ok(val); }
        Err(unsupported(self.function, format!("native value type mismatch: {} -> {}", from.display(), to.display())))
    }
}
impl<'a> Codegen<'a> {
    fn emit_binary(&mut self, left: String, operator: BinaryOperator, right: String, ty: Type) -> Result<(String, Type), String> {
        match operator {
            BinaryOperator::Equal | BinaryOperator::NotEqual | BinaryOperator::Less | BinaryOperator::LessEqual | BinaryOperator::Greater | BinaryOperator::GreaterEqual => {
                if matches!(ty, Type::F32 | Type::F64) {
                    let ty_ir = llvm_type(ty).unwrap();
                    let pred = match operator {
                        BinaryOperator::Equal => "oeq",
                        BinaryOperator::NotEqual => "one",
                        BinaryOperator::Less => "olt",
                        BinaryOperator::LessEqual => "ole",
                        BinaryOperator::Greater => "ogt",
                        BinaryOperator::GreaterEqual => "oge",
                        _ => unreachable!(),
                    };
                    let tmp = self.fresh_temp();
                    self.emit_instr(format!("{} = fcmp {} {} {}, {}", tmp, pred, ty_ir, left, right));
                    return Ok((tmp, Type::Bool));
                }
                if !ty.is_integer() && ty != Type::Bool {
                    return Err(unsupported(self.function, "native comparison type is not supported".to_string()));
                }
                let ty_ir = llvm_type(ty).unwrap();
                let pred = match operator {
                    BinaryOperator::Equal => "eq",
                    BinaryOperator::NotEqual => "ne",
                    BinaryOperator::Less if ty.is_signed_integer() => "slt",
                    BinaryOperator::Less => "ult",
                    BinaryOperator::LessEqual if ty.is_signed_integer() => "sle",
                    BinaryOperator::LessEqual => "ule",
                    BinaryOperator::Greater if ty.is_signed_integer() => "sgt",
                    BinaryOperator::Greater => "ugt",
                    BinaryOperator::GreaterEqual if ty.is_signed_integer() => "sge",
                    BinaryOperator::GreaterEqual => "uge",
                    _ => unreachable!(),
                };
                let tmp = self.fresh_temp();
                self.emit_instr(format!("{} = icmp {} {} {}, {}", tmp, pred, ty_ir, left, right));
                Ok((tmp, Type::Bool))
            }
            BinaryOperator::Add | BinaryOperator::Subtract | BinaryOperator::Multiply | BinaryOperator::Divide | BinaryOperator::Remainder => {
                if matches!(ty, Type::F32 | Type::F64) {
                    return self.emit_float_arith(left, operator, right, ty);
                }
                if !ty.is_integer() {
                    return Err(unsupported(self.function, "native arithmetic currently requires integer or float operands".to_string()));
                }
                self.emit_int_arith(left, operator, right, ty)
            }
            BinaryOperator::And | BinaryOperator::Or | BinaryOperator::NullCoalesce => {
                Err(unsupported(self.function, "short-circuit operators handled separately".to_string()))
            }
        }
    }

    fn emit_float_arith(&mut self, left: String, operator: BinaryOperator, right: String, ty: Type) -> Result<(String, Type), String> {
        let ty_ir = llvm_type(ty).unwrap();
        match operator {
            BinaryOperator::Add => { let t=self.fresh_temp(); self.emit_instr(format!("{} = fadd {} {}, {}", t, ty_ir, left, right)); self.emit_finite_check(&t, ty)?; Ok((t, ty)) }
            BinaryOperator::Subtract => { let t=self.fresh_temp(); self.emit_instr(format!("{} = fsub {} {}, {}", t, ty_ir, left, right)); self.emit_finite_check(&t, ty)?; Ok((t, ty)) }
            BinaryOperator::Multiply => { let t=self.fresh_temp(); self.emit_instr(format!("{} = fmul {} {}, {}", t, ty_ir, left, right)); self.emit_finite_check(&t, ty)?; Ok((t, ty)) }
            BinaryOperator::Divide => {
                let zero = if ty == Type::F32 { "0.000000e+00".to_string() } else { "0.000000e+00".to_string() };
                let is_zero = self.fresh_temp();
                self.emit_instr(format!("{} = fcmp oeq {} {}, {}", is_zero, ty_ir, right, zero));
                self.emit_trap_if(is_zero, "INTEGER_DIVISION_BY_ZERO")?;
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = fdiv {} {}, {}", t, ty_ir, left, right));
                self.emit_finite_check(&t, ty)?;
                Ok((t, ty))
            }
            BinaryOperator::Remainder => Err(unsupported(self.function, "floating-point remainder is not yet lowered".to_string())),
            _ => Err(unsupported(self.function, "unsupported floating-point operator".to_string())),
        }
    }
}
impl<'a> Codegen<'a> {
    fn emit_int_arith(&mut self, left: String, operator: BinaryOperator, right: String, ty: Type) -> Result<(String, Type), String> {
        let signed = ty.is_signed_integer();
        let ty_ir = llvm_type(ty).unwrap();
        match operator {
            BinaryOperator::Add => {
                let (val, ov) = self.emit_checked_add(left, right, ty, signed)?;
                self.emit_overflow_trap(ov, "INTEGER_OVERFLOW")?;
                Ok((val, ty))
            }
            BinaryOperator::Subtract => {
                let (val, ov) = self.emit_checked_sub(left, right, ty, signed)?;
                self.emit_overflow_trap(ov, "INTEGER_OVERFLOW")?;
                Ok((val, ty))
            }
            BinaryOperator::Multiply => {
                let (val, ov) = self.emit_checked_mul(left, right, ty, signed)?;
                self.emit_overflow_trap(ov, "INTEGER_OVERFLOW")?;
                Ok((val, ty))
            }
            BinaryOperator::Divide => {
                let is_zero = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq {} {}, 0", is_zero, ty_ir, right));
                self.emit_trap_if(is_zero, "INTEGER_DIVISION_BY_ZERO")?;
                if signed {
                    let min_val = match ty { Type::I32 => i32::MIN as i128, Type::I64 => i64::MIN as i128, _ => 0 };
                    let is_min = self.fresh_temp();
                    self.emit_instr(format!("{} = icmp eq {} {}, {}", is_min, ty_ir, left, format_i128(min_val, ty)));
                    let is_neg1 = self.fresh_temp();
                    self.emit_instr(format!("{} = icmp eq {} {}, -1", is_neg1, ty_ir, right));
                    let ov = self.fresh_temp();
                    self.emit_instr(format!("{} = and i1 {}, {}", ov, is_min, is_neg1));
                    self.emit_overflow_trap(ov, "INTEGER_OVERFLOW")?;
                    let t = self.fresh_temp();
                    self.emit_instr(format!("{} = sdiv {} {}, {}", t, ty_ir, left, right));
                    Ok((t, ty))
                } else {
                    let t = self.fresh_temp();
                    self.emit_instr(format!("{} = udiv {} {}, {}", t, ty_ir, left, right));
                    Ok((t, ty))
                }
            }
            BinaryOperator::Remainder => {
                let is_zero = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq {} {}, 0", is_zero, ty_ir, right));
                self.emit_trap_if(is_zero, "INTEGER_DIVISION_BY_ZERO")?;
                if signed {
                    let min_val = match ty { Type::I32 => i32::MIN as i128, Type::I64 => i64::MIN as i128, _ => 0 };
                    let is_min = self.fresh_temp();
                    self.emit_instr(format!("{} = icmp eq {} {}, {}", is_min, ty_ir, left, format_i128(min_val, ty)));
                    let is_neg1 = self.fresh_temp();
                    self.emit_instr(format!("{} = icmp eq {} {}, -1", is_neg1, ty_ir, right));
                    let ov = self.fresh_temp();
                    self.emit_instr(format!("{} = and i1 {}, {}", ov, is_min, is_neg1));
                    self.emit_overflow_trap(ov, "INTEGER_OVERFLOW")?;
                    let t = self.fresh_temp();
                    self.emit_instr(format!("{} = srem {} {}, {}", t, ty_ir, left, right));
                    Ok((t, ty))
                } else {
                    let t = self.fresh_temp();
                    self.emit_instr(format!("{} = urem {} {}, {}", t, ty_ir, left, right));
                    Ok((t, ty))
                }
            }
            _ => Err(unsupported(self.function, "unsupported integer operator".to_string())),
        }
    }

    fn emit_checked_add(&mut self, left: String, right: String, ty: Type, signed: bool) -> Result<(String, String), String> {
        self.emit_checked_binop("add", left, right, ty, signed)
    }
    fn emit_checked_sub(&mut self, left: String, right: String, ty: Type, signed: bool) -> Result<(String, String), String> {
        self.emit_checked_binop("sub", left, right, ty, signed)
    }
    fn emit_checked_mul(&mut self, left: String, right: String, ty: Type, signed: bool) -> Result<(String, String), String> {
        self.emit_checked_binop("mul", left, right, ty, signed)
    }
    fn emit_checked_binop(&mut self, op: &str, left: String, right: String, ty: Type, signed: bool) -> Result<(String, String), String> {
        let ty_ir = llvm_type(ty).unwrap();
        let intrinsic = match (op, signed) {
            ("add", true) => "llvm.sadd.with.overflow",
            ("add", false) => "llvm.uadd.with.overflow",
            ("sub", true) => "llvm.ssub.with.overflow",
            ("sub", false) => "llvm.usub.with.overflow",
            ("mul", true) => "llvm.smul.with.overflow",
            ("mul", false) => "llvm.umul.with.overflow",
            _ => return Err(unsupported(self.function, "unsupported overflow op".to_string())),
        };
        let pair = self.fresh_temp();
        self.emit_instr(format!("{} = call {{ {}, i1 }} @{}.{}({} {}, {} {})", pair, ty_ir, intrinsic, ty_ir, ty_ir, left, ty_ir, right));
        let val = self.fresh_temp();
        self.emit_instr(format!("{} = extractvalue {{ {}, i1 }} {}, 0", val, ty_ir, pair));
        let ov = self.fresh_temp();
        self.emit_instr(format!("{} = extractvalue {{ {}, i1 }} {}, 1", ov, ty_ir, pair));
        Ok((val, ov))
    }
}
impl<'a> Codegen<'a> {
    fn emit_call(&mut self, expression: &Expression, expected: Option<Type>) -> Result<Option<(String, Type)>, String> {
        let Expression::Call { name, arguments, .. } = expression else {
            return Err(unsupported(self.function, "expected a function call expression".to_string()));
        };

        if let Some(target) = numeric_cast_target(name) {
            let (val, ty) = self.emit_numeric_cast(arguments, target, expected)?;
            return Ok(Some((val, ty)));
        }

        let Some(callee) = self.functions.get(name).cloned() else {
            return Err(unsupported(self.function, format!("built-in or unresolved call '{name}' is not yet lowered")));
        };
        if arguments.len() != callee.parameter_types.len() {
            return Err(unsupported(self.function, format!("call to '{name}' has an invalid argument count")));
        }

        let mut arg_vals = Vec::new();
        for (arg, param_ty) in arguments.iter().zip(callee.parameter_types.iter()) {
            let (v, t) = self.emit_expression(arg, Some(*param_ty))?;
            if t != *param_ty {
                return Err(unsupported(self.function, format!("argument type mismatch in call to '{name}'")));
            }
            let coerced = self.coerce_to_type(v, t, *param_ty)?;
            let ty_ir = llvm_type(*param_ty).unwrap();
            arg_vals.push(format!("{} {}", ty_ir, coerced));
        }

        if callee.return_type == Type::Void {
            self.emit_instr(format!("call void @{}({})", sanitize_symbol(name), arg_vals.join(", ")));
            Ok(None)
        } else {
            let ret_ir = llvm_type(callee.return_type).unwrap();
            let tmp = self.fresh_temp();
            self.emit_instr(format!("{} = call {} @{}({})", tmp, ret_ir, sanitize_symbol(name), arg_vals.join(", ")));
            Ok(Some((tmp, callee.return_type)))
        }
    }

    fn emit_numeric_cast(&mut self, arguments: &[Expression], target: Type, _expected: Option<Type>) -> Result<(String, Type), String> {
        let [argument] = arguments else {
            return Err(unsupported(self.function, "numeric casts require exactly one argument".to_string()));
        };
        let (value, source) = self.emit_expression(argument, None)?;
        if source.is_integer() && target.is_integer() {
            return self.emit_integer_cast(value, source, target);
        }
        if source.is_integer() && matches!(target, Type::F32 | Type::F64) {
            let to_ir = llvm_type(target).unwrap();
            let from_ir = llvm_type(source).unwrap();
            let op = if source.is_signed_integer() { "sitofp" } else { "uitofp" };
            let tmp = self.fresh_temp();
            self.emit_instr(format!("{} = {} {} {} to {}", tmp, op, from_ir, value, to_ir));
            self.emit_finite_check(&tmp, target)?;
            return Ok((tmp, target));
        }
        if matches!(source, Type::F32 | Type::F64) && matches!(target, Type::F32 | Type::F64) {
            let to_ir = llvm_type(target).unwrap();
            let from_ir = llvm_type(source).unwrap();
            let tmp = self.fresh_temp();
            let op = if source == Type::F32 && target == Type::F64 { "fpext" } else if source == Type::F64 && target == Type::F32 { "fptrunc" } else { "" };
            if op.is_empty() {
                return Ok((value, target));
            }
            self.emit_instr(format!("{} = {} {} {} to {}", tmp, op, from_ir, value, to_ir));
            self.emit_finite_check(&tmp, target)?;
            return Ok((tmp, target));
        }
        if matches!(source, Type::F32 | Type::F64) && target.is_integer() {
            return self.emit_float_to_int_cast(value, source, target);
        }
        Err(unsupported(self.function, format!("cannot cast {} to {}", source.display(), target.display())))
    }
}
impl<'a> Codegen<'a> {
    fn emit_integer_cast(&mut self, value: String, source: Type, target: Type) -> Result<(String, Type), String> {
        let source_ir = llvm_type(source).unwrap();
        let target_ir = llvm_type(target).unwrap();
        let src_bits = int_bits(source);
        let tgt_bits = int_bits(target);

        // range check
        let mut out_of_range: Option<String> = None;
        if source.is_signed_integer() {
            if target.is_signed_integer() && tgt_bits >= src_bits {
                // widening signed -> signed, ok
            } else if target.is_signed_integer() {
                let max = signed_max(target);
                let min = signed_min(target);
                let above = self.fresh_temp();
                self.emit_instr(format!("{} = icmp sgt {} {}, {}", above, source_ir, value, format_i128(max, source)));
                let below = self.fresh_temp();
                self.emit_instr(format!("{} = icmp slt {} {}, {}", below, source_ir, value, format_i128(min, source)));
                let ov = self.fresh_temp();
                self.emit_instr(format!("{} = or i1 {}, {}", ov, above, below));
                out_of_range = Some(ov);
            } else {
                let neg = self.fresh_temp();
                self.emit_instr(format!("{} = icmp slt {} {}, 0", neg, source_ir, value));
                if tgt_bits >= src_bits {
                    out_of_range = Some(neg);
                } else {
                    let above = self.fresh_temp();
                    self.emit_instr(format!("{} = icmp ugt {} {}, {}", above, source_ir, value, format_i128(unsigned_max(target) as i128, source)));
                    let ov = self.fresh_temp();
                    self.emit_instr(format!("{} = or i1 {}, {}", ov, neg, above));
                    out_of_range = Some(ov);
                }
            }
        } else {
            // unsigned source
            if target.is_signed_integer() || tgt_bits < src_bits {
                let max = if target.is_signed_integer() { signed_max(target) as u128 } else { unsigned_max(target) };
                let above = self.fresh_temp();
                self.emit_instr(format!("{} = icmp ugt {} {}, {}", above, source_ir, value, format_u128(max, source)));
                out_of_range = Some(above);
            }
        }
        if let Some(ov) = out_of_range {
            self.emit_overflow_trap(ov, "INTEGER_OVERFLOW")?;
        }

        let result = if src_bits == tgt_bits {
            value
        } else if src_bits < tgt_bits {
            let op = if source.is_signed_integer() { "sext" } else { "zext" };
            let t = self.fresh_temp();
            self.emit_instr(format!("{} = {} {} {} to {}", t, op, source_ir, value, target_ir));
            t
        } else {
            let t = self.fresh_temp();
            self.emit_instr(format!("{} = trunc {} {} to {}", t, source_ir, value, target_ir));
            t
        };
        Ok((result, target))
    }

    fn emit_float_to_int_cast(&mut self, value: String, source: Type, target: Type) -> Result<(String, Type), String> {
        let _src_ir = llvm_type(source).unwrap();
        let tgt_ir = llvm_type(target).unwrap();
        let (v, _v_ir) = if source == Type::F32 {
            let t = self.fresh_temp();
            self.emit_instr(format!("{} = fpext float {} to double", t, value));
            (t, "double".to_string())
        } else {
            (value, "double".to_string())
        };

        // finite check
        let abs = self.fresh_temp();
        self.emit_instr(format!("{} = call double @llvm.fabs.f64(double {})", abs, v));
        let max_f64 = "0x7FEFFFFFFFFFFFFF"; // f64::MAX
        let finite = self.fresh_temp();
        self.emit_instr(format!("{} = fcmp ole double {}, {}", finite, abs, max_f64));
        self.emit_trap_if_not(finite, "INTEGER_OVERFLOW")?;

        // bounds check
        let lower_bound = if target.is_signed_integer() {
            -(2f64.powi((int_bits(target) - 1) as i32))
        } else { 0.0 };
        let upper_bound = 2f64.powi((int_bits(target) - if target.is_signed_integer() { 1 } else { 0 }) as i32);
        let lower = format_float_f64(lower_bound);
        let upper = format_float_f64(upper_bound);
        let below = self.fresh_temp();
        self.emit_instr(format!("{} = fcmp olt double {}, {}", below, v, lower));
        let above = self.fresh_temp();
        self.emit_instr(format!("{} = fcmp oge double {}, {}", above, v, upper));
        let oor = self.fresh_temp();
        self.emit_instr(format!("{} = or i1 {}, {}", oor, below, above));
        self.emit_overflow_trap(oor, "INTEGER_OVERFLOW")?;

        // convert
        let op = if target.is_signed_integer() { "fptosi" } else { "fptoui" };
        let conv = self.fresh_temp();
        self.emit_instr(format!("{} = {} double {} to {}", conv, op, v, tgt_ir));

        // round-trip check for integrality
        let back_op = if target.is_signed_integer() { "sitofp" } else { "uitofp" };
        let back = self.fresh_temp();
        self.emit_instr(format!("{} = {} {} {} to double", back, back_op, tgt_ir, conv));
        let eq = self.fresh_temp();
        self.emit_instr(format!("{} = fcmp oeq double {}, {}", eq, v, back));
        self.emit_trap_if_not(eq, "INTEGER_OVERFLOW")?;

        Ok((conv, target))
    }
}
impl<'a> Codegen<'a> {
    fn emit_overflow_trap(&mut self, overflowed: String, kind: &str) -> Result<(), String> {
        self.emit_trap_if(overflowed, kind)
    }

    fn emit_trap_if(&mut self, cond: String, kind: &str) -> Result<(), String> {
        if self.is_terminated() { return Ok(()); }
        let trap_block = self.fresh_block("trap");
        let cont_block = self.fresh_block("cont");
        self.emit_terminator(format!("br i1 {}, label %{}, label %{}", cond, trap_block, cont_block));
        self.set_block(trap_block.clone());
        self.emit_trap_body(kind)?;
        self.set_block(cont_block);
        Ok(())
    }

    fn emit_trap_if_not(&mut self, cond: String, kind: &str) -> Result<(), String> {
        if self.is_terminated() { return Ok(()); }
        let trap_block = self.fresh_block("trap");
        let cont_block = self.fresh_block("cont");
        self.emit_terminator(format!("br i1 {}, label %{}, label %{}", cond, cont_block, trap_block));
        self.set_block(trap_block.clone());
        self.emit_trap_body(kind)?;
        self.set_block(cont_block);
        Ok(())
    }

    fn emit_trap_body(&mut self, _kind: &str) -> Result<(), String> {
        // Call llvm.trap() - noreturn
        self.emit_instr("call void @llvm.trap()".to_string());
        self.emit_terminator("unreachable".to_string());
        Ok(())
    }

    fn emit_finite_check(&mut self, val: &str, ty: Type) -> Result<(), String> {
        let ty_ir = llvm_type(ty).unwrap();
        let abs = self.fresh_temp();
        let fabs_intrinsic = if ty == Type::F32 { "llvm.fabs.f32" } else { "llvm.fabs.f64" };
        self.emit_instr(format!("{} = call {} @{}({} {})", abs, ty_ir, fabs_intrinsic, ty_ir, val));
        let max_const = if ty == Type::F32 { "0x47EFFFFFE0000000" } else { "0x7FEFFFFFFFFFFFFF" };
        let finite = self.fresh_temp();
        self.emit_instr(format!("{} = fcmp ole {} {}, {}", finite, ty_ir, abs, max_const));
        self.emit_trap_if_not(finite, "INTEGER_OVERFLOW")?;
        Ok(())
    }
}

fn definitely_terminates(statements: &[Statement]) -> bool {
    match statements.last() {
        Some(Statement::Return { .. } | Statement::Break { .. } | Statement::Continue { .. }) => true,
        Some(Statement::If { then_branch, else_branch, .. }) => definitely_terminates(then_branch) && definitely_terminates(else_branch),
        _ => false,
    }
}
fn llvm_type(ty: Type) -> Result<&'static str, ()> {
    match ty {
        Type::I32 | Type::U32 => Ok("i32"),
        Type::I64 | Type::U64 => Ok("i64"),
        Type::F32 => Ok("float"),
        Type::F64 => Ok("double"),
        Type::Bool => Ok("i1"),
        Type::Void => Ok("void"),
        _ => Err(()),
    }
}

fn align_of(ty: Type) -> usize {
    match ty {
        Type::I32 | Type::U32 | Type::F32 => 4,
        Type::I64 | Type::U64 | Type::F64 => 8,
        Type::Bool => 1,
        _ => 1,
    }
}

fn int_bits(ty: Type) -> u32 {
    match ty { Type::I32 | Type::U32 => 32, Type::I64 | Type::U64 => 64, _ => 0 }
}
fn signed_min(ty: Type) -> i128 { match ty { Type::I32 => i32::MIN as i128, Type::I64 => i64::MIN as i128, _ => 0 } }
fn signed_max(ty: Type) -> i128 { match ty { Type::I32 => i32::MAX as i128, Type::I64 => i64::MAX as i128, _ => 0 } }
fn unsigned_max(ty: Type) -> u128 { match ty { Type::U32 => u32::MAX as u128, Type::I32 => u32::MAX as u128, Type::U64 | Type::I64 => u64::MAX as u128, _ => 0 } }

fn format_i128(value: i128, ty: Type) -> String {
    match ty {
        Type::I32 => (value as i32).to_string(),
        Type::I64 => (value as i64).to_string(),
        Type::U32 => (value as u32).to_string(),
        Type::U64 => (value as u64).to_string(),
        _ => value.to_string(),
    }
}
fn format_u128(value: u128, ty: Type) -> String {
    match ty {
        Type::I32 | Type::U32 => (value as u32).to_string(),
        Type::I64 | Type::U64 => (value as u64).to_string(),
        _ => value.to_string(),
    }
}

fn format_float_f64(v: f64) -> String {
    if v.is_nan() { return "0x7FF8000000000000".to_string(); }
    if v.is_infinite() { return if v.is_sign_positive() { "0x7FF0000000000000" } else { "0xFFF0000000000000" }.to_string(); }
    // Use hex float representation for exact LLVM IR round-trip
    let bits = v.to_bits();
    format!("0x{:016X}", bits)
}
fn format_float_f32(v: f32) -> String {
    if v.is_nan() { return "0x7FF8000000000000".to_string(); }
    if v.is_infinite() { return if v.is_sign_positive() { "0x7FF0000000000000" } else { "0xFFF0000000000000" }.to_string(); }
    // LLVM IR textual format expects float constants as double-precision hex
    format!("0x{:016X}", (v as f64).to_bits())
}
fn sanitize_symbol(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' { out.push(ch); }
        else { out.push('_'); }
    }
    if out.is_empty() { "_".to_string() } else { out }
}

fn block_sort_key(name: &str) -> (usize, String) {
    // names like "if.then.3" - sort by trailing number if present
    if let Some(pos) = name.rfind('.') {
        if let Ok(n) = name[pos+1..].parse::<usize>() {
            return (n, name[..pos].to_string());
        }
    }
    (usize::MAX, name.to_string())
}

fn emit_object(ir: &str, target_triple: &str) -> Result<Vec<u8>, String> {
    let llc = find_llc().ok_or_else(|| {
        "LLVM backend requires 'llc' but it was not found. Install LLVM or add llc to PATH (LLVM tools from rustup are supported).".to_string()
    })?;

    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("lumex-llvm-{}-{}", pid, stamp));
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create temp dir for LLVM emit: {e}"))?;
    let ll_path = dir.join("module.ll");
    let obj_path = dir.join("module.obj");
    fs::write(&ll_path, ir).map_err(|e| format!("cannot write LLVM IR: {e}"))?;

    let mut cmd = Command::new(&llc);
    cmd.arg("-filetype=obj")
        .arg(format!("-mtriple={}", target_triple))
        .arg("-O0")
        .arg(&ll_path)
        .arg("-o")
        .arg(&obj_path);

    let output = cmd.output().map_err(|e| format!("failed to run llc '{}': {e}", llc.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let _ = fs::remove_dir_all(&dir);
        return Err(format!("llc failed for target '{target_triple}': {}{}", stderr.trim(), if stdout.trim().is_empty() { "".to_string() } else { format!("\n{}", stdout.trim()) }));
    }
    let bytes = fs::read(&obj_path).map_err(|e| format!("cannot read emitted object: {e}"))?;
    let _ = fs::remove_dir_all(&dir);
    Ok(bytes)
}

fn find_llc() -> Option<PathBuf> {
    // env override
    for key in ["LUMEX_LLC", "LLVM_LLC", "LLC"] {
        if let Ok(v) = std::env::var(key) {
            let p = PathBuf::from(v);
            if p.is_file() { return Some(p); }
        }
    }
    // PATH
    if let Some(p) = which("llc") { return Some(p); }
    // rustup llvm-tools
    if let Some(home) = home_dir() {
        let rustup = home.join(".rustup").join("toolchains");
        if let Ok(entries) = fs::read_dir(&rustup) {
            let mut candidates: Vec<PathBuf> = Vec::new();
            for entry in entries.flatten() {
                let bin = entry.path().join("lib").join("rustlib");
                if let Ok(rustlibs) = fs::read_dir(&bin) {
                    for rl in rustlibs.flatten() {
                        let p = rl.path().join("bin").join(if cfg!(windows) { "llc.exe" } else { "llc" });
                        if p.is_file() { candidates.push(p); }
                    }
                }
            }
            candidates.sort();
            if let Some(p) = candidates.into_iter().next() { return Some(p); }
        }
    }
    // common install locations
    let common = [
        r"C:\Program Files\LLVM\bin\llc.exe",
        r"C:\Program Files (x86)\LLVM\bin\llc.exe",
        "/usr/bin/llc",
        "/usr/local/bin/llc",
        "/opt/homebrew/opt/llvm/bin/llc",
    ];
    for c in common { let p = PathBuf::from(c); if p.is_file() { return Some(p); } }
    None
}

fn which(name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{}.exe", name) } else { name.to_string() };
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let p = dir.join(&exe);
        if p.is_file() { return Some(p); }
    }
    None
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::parse_target;

    #[test]
    fn maps_named_device_targets_to_architecture_triples() {
        for (target, expected) in [
            ("Android", "aarch64-linux-android"),
            ("iOS", "aarch64-apple-ios"),
            ("Web (WASM)", "wasm32-unknown-unknown"),
            ("Embedded/IoT", "thumbv7em-none-eabihf"),
            ("HarmonyOS", "aarch64-unknown-linux-ohos"),
        ] {
            assert_eq!(parse_target(target).unwrap(), expected);
        }
    }
}
