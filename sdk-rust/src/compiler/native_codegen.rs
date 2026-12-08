use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{
    numeric_cast_target, BinaryOperator, ElementType, Expression, Function as LumexFunction,
    Program, Statement, Type, UnaryOperator,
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
    target_triple: String,
    _data_layout: String,
    temp_counter: usize,
    block_counter: usize,
    string_counter: &'a mut usize,
    locals: HashMap<String, (Type, String)>,
    current_block: String,
    block_instructions: HashMap<String, Vec<String>>,
    block_terminated: HashMap<String, bool>,
    loops: Vec<LoopLabels>,
    globals: Vec<String>,
    string_globals: &'a mut HashMap<String, String>,
    externs: &'a mut BTreeSet<String>,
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
    let mut string_counter: usize = 0;
    let mut string_globals: HashMap<String, String> = HashMap::new();
    let mut externs: BTreeSet<String> = BTreeSet::new();
    for function in &program.functions {
        let mut cg = Codegen::new(
            program,
            function,
            &functions,
            &target_triple,
            &data_layout,
            &mut string_counter,
            &mut string_globals,
            &mut externs,
        );
        let body = cg.emit_function()?;
        all_globals.extend(cg.globals);
        bodies.push_str(&body);
        bodies.push('\n');
    }

    for ext in &externs {
        module.push_str(ext);
        if !ext.ends_with('\n') {
            module.push('\n');
        }
    }
    if !externs.is_empty() {
        module.push('\n');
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
    if cfg!(all(
        target_arch = "x86_64",
        target_os = "windows",
        target_env = "msvc"
    )) {
        "x86_64-pc-windows-msvc".to_string()
    } else if cfg!(all(
        target_arch = "x86_64",
        target_os = "windows",
        target_env = "gnu"
    )) {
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
        "x86_64-pc-windows-msvc" => {
            Some("e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128")
        }
        "x86_64-pc-windows-gnu" => {
            Some("e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128")
        }
        "x86_64-unknown-linux-gnu" => {
            Some("e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128")
        }
        "x86_64-apple-darwin" => {
            Some("e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128")
        }
        "aarch64-apple-darwin" => Some("e-m:o-i64:64-i128:128-n32:64-S128-Fn32"),
        "aarch64-apple-ios" => Some("e-m:o-i64:64-i128:128-n32:64-S128-Fn32"),
        "aarch64-linux-android" => Some("e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"),
        "aarch64-unknown-linux-ohos" => {
            Some("e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32")
        }
        "wasm32-unknown-unknown" => {
            Some("e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20")
        }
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
        string_counter: &'a mut usize,
        string_globals: &'a mut HashMap<String, String>,
        externs: &'a mut BTreeSet<String>,
    ) -> Self {
        let mut block_instructions = HashMap::new();
        let mut block_terminated = HashMap::new();
        block_instructions.insert("entry".to_string(), Vec::new());
        block_terminated.insert("entry".to_string(), false);
        Self {
            _program: program,
            function,
            functions,
            target_triple: target_triple.to_string(),
            _data_layout: data_layout.to_string(),
            temp_counter: 0,
            block_counter: 0,
            string_counter,
            locals: HashMap::new(),
            current_block: "entry".to_string(),
            block_instructions,
            block_terminated,
            loops: Vec::new(),
            globals: Vec::new(),
            string_globals,
            externs,
        }
    }

    fn emit_function(&mut self) -> Result<String, String> {
        let mut params_ir = Vec::new();
        let mut param_names = Vec::new();
        for (i, param) in self.function.params.iter().enumerate() {
            let ty = llvm_type(param.ty).map_err(|_| {
                unsupported(
                    self.function,
                    format!("unsupported parameter type '{}'", param.name),
                )
            })?;
            let name = format!("%arg{}", i);
            params_ir.push(format!("{} {}", ty, name));
            param_names.push((param.name.clone(), param.ty, name));
        }

        let ret_ty = if self.function.return_type == Type::Void {
            "void".to_string()
        } else {
            llvm_type(self.function.return_type)
                .map_err(|_| unsupported(self.function, "unsupported return type".to_string()))?
                .to_string()
        };

        // Allocate locals for params in entry block
        for (name, ty, arg_name) in param_names {
            let alloca = self.fresh_temp();
            let ty_ir = llvm_type(ty).unwrap();
            self.emit_instr(format!(
                "{} = alloca {}, align {}",
                alloca,
                ty_ir,
                align_of(ty)
            ));
            let store_val = self.coerce_to_type(arg_name, ty, ty)?;
            self.emit_instr(format!(
                "store {} {}, ptr {}, align {}",
                ty_ir,
                store_val,
                alloca,
                align_of(ty)
            ));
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
        let mut rest: Vec<String> = self
            .block_instructions
            .keys()
            .filter(|k| k.as_str() != "entry")
            .cloned()
            .collect();
        rest.sort_by_key(|b| block_sort_key(b));
        for b in rest {
            if seen.insert(b.clone()) {
                block_order.push(b);
            }
        }

        for block in block_order {
            let Some(instrs) = self.block_instructions.get(&block) else {
                continue;
            };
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
        if self
            .block_terminated
            .get(&self.current_block)
            .copied()
            .unwrap_or(true)
        {
            return;
        }
        self.block_instructions
            .entry(self.current_block.clone())
            .or_default()
            .push(instr);
    }

    fn emit_terminator(&mut self, instr: String) {
        if self
            .block_terminated
            .get(&self.current_block)
            .copied()
            .unwrap_or(true)
        {
            return;
        }
        self.block_instructions
            .entry(self.current_block.clone())
            .or_default()
            .push(instr);
        self.block_terminated
            .insert(self.current_block.clone(), true);
    }

    fn set_block(&mut self, block: String) {
        self.current_block = block;
    }

    fn is_terminated(&self) -> bool {
        self.block_terminated
            .get(&self.current_block)
            .copied()
            .unwrap_or(true)
    }
}
impl<'a> Codegen<'a> {
    fn emit_statements(&mut self, statements: &[Statement]) -> Result<bool, String> {
        for (index, statement) in statements.iter().enumerate() {
            if self.is_terminated() {
                return Ok(true);
            }
            match statement {
                Statement::Let {
                    name,
                    declared_type,
                    initializer,
                    ..
                } => {
                    if self.locals.contains_key(name) {
                        return Err(unsupported(
                            self.function,
                            format!("shadowing local '{name}' is not yet lowered"),
                        ));
                    }
                    let (val, ty) = self.emit_expression(initializer, *declared_type)?;
                    let var_ty = declared_type.unwrap_or(ty);
                    let coerced = self.coerce_to_type(val, ty, var_ty)?;
                    let ty_ir = llvm_type(var_ty).map_err(|_| {
                        unsupported(self.function, "unsupported local type".to_string())
                    })?;
                    let alloca = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = alloca {}, align {}",
                        alloca,
                        ty_ir,
                        align_of(var_ty)
                    ));
                    self.emit_instr(format!(
                        "store {} {}, ptr {}, align {}",
                        ty_ir,
                        coerced,
                        alloca,
                        align_of(var_ty)
                    ));
                    self.locals.insert(name.clone(), (var_ty, alloca));
                }
                Statement::Assign { name, value, .. } => {
                    let Some((var_ty, ptr)) = self.locals.get(name).cloned() else {
                        return Err(unsupported(
                            self.function,
                            format!("assignment to '{name}' is not supported"),
                        ));
                    };
                    let (val, ty) = self.emit_expression(value, Some(var_ty))?;
                    let coerced = self.coerce_to_type(val, ty, var_ty)?;
                    let ty_ir = llvm_type(var_ty).unwrap();
                    self.emit_instr(format!(
                        "store {} {}, ptr {}, align {}",
                        ty_ir,
                        coerced,
                        ptr,
                        align_of(var_ty)
                    ));
                }
                Statement::Return { value, .. } => {
                    if index + 1 != statements.len() {
                        return Err(unsupported(
                            self.function,
                            "statements after a return are not supported".to_string(),
                        ));
                    }
                    if let Some(expr) = value {
                        if self.function.return_type == Type::Void {
                            return Err(unsupported(
                                self.function,
                                "return value in void function".to_string(),
                            ));
                        }
                        let (val, ty) =
                            self.emit_expression(expr, Some(self.function.return_type))?;
                        let coerced = self.coerce_to_type(val, ty, self.function.return_type)?;
                        let ty_ir = llvm_type(self.function.return_type).unwrap();
                        self.emit_terminator(format!("ret {} {}", ty_ir, coerced));
                    } else {
                        if self.function.return_type != Type::Void {
                            return Err(unsupported(
                                self.function,
                                "missing return value".to_string(),
                            ));
                        }
                        self.emit_terminator("ret void".to_string());
                    }
                    return Ok(true);
                }
                Statement::If {
                    condition,
                    then_branch,
                    else_branch,
                    ..
                } => {
                    let (cond_val, cond_ty) = self.emit_expression(condition, Some(Type::Bool))?;
                    let cond = self.coerce_to_bool(cond_val, cond_ty)?;
                    let then_block = self.fresh_block("if.then");
                    let else_block = self.fresh_block("if.else");
                    let needs_merge =
                        !definitely_terminates(then_branch) || !definitely_terminates(else_branch);
                    let merge_block = if needs_merge {
                        Some(self.fresh_block("if.merge"))
                    } else {
                        None
                    };

                    self.emit_terminator(format!(
                        "br i1 {}, label %{}, label %{}",
                        cond, then_block, else_block
                    ));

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
                Statement::While {
                    condition, body, ..
                } => {
                    self.emit_while(condition, body)?;
                }
                Statement::Break { .. } => {
                    let Some(loop_ctx) = self.loops.last() else {
                        return Err(unsupported(
                            self.function,
                            "'break' has no active native loop".to_string(),
                        ));
                    };
                    let target = loop_ctx.break_label.clone();
                    self.emit_terminator(format!("br label %{}", target));
                    return Ok(true);
                }
                Statement::Continue { .. } => {
                    let Some(loop_ctx) = self.loops.last() else {
                        return Err(unsupported(
                            self.function,
                            "'continue' has no active native loop".to_string(),
                        ));
                    };
                    let target = loop_ctx.continue_label.clone();
                    self.emit_terminator(format!("br label %{}", target));
                    return Ok(true);
                }
                Statement::For {
                    name,
                    start,
                    end,
                    body,
                    ..
                } => {
                    self.emit_for(name, start, end, body)?;
                }
                Statement::IndexAssign {
                    name, index, value, ..
                } => {
                    let Some((var_ty, ptr)) = self.locals.get(name).cloned() else {
                        return Err(unsupported(
                            self.function,
                            format!("index assignment to '{name}' is not supported"),
                        ));
                    };
                    let Type::List(elem) = var_ty else {
                        return Err(unsupported(
                            self.function,
                            format!(
                                "native index assignment only supports lists, got {}",
                                var_ty.display()
                            ),
                        ));
                    };
                    let elem_ty = elem.ty();
                    let elem_ir = llvm_type(elem_ty).map_err(|_| {
                        unsupported(self.function, "unsupported list element type".to_string())
                    })?;
                    let elem_align = align_of(elem_ty);
                    let (idx_val, idx_ty) = self.emit_expression(index, None)?;
                    let idx32 = self.emit_to_i32(idx_val, idx_ty)?;
                    let idx64 = self.fresh_temp();
                    self.emit_instr(format!("{} = sext i32 {} to i64", idx64, idx32));
                    let (val, val_ty) = self.emit_expression(value, Some(elem_ty))?;
                    let coerced = self.coerce_to_type(val, val_ty, elem_ty)?;
                    let hdr = self.fresh_temp();
                    self.emit_instr(format!("{} = load ptr, ptr {}, align 8", hdr, ptr));
                    let data_slot = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = getelementptr i8, ptr {}, i64 16",
                        data_slot, hdr
                    ));
                    let data = self.fresh_temp();
                    self.emit_instr(format!("{} = load ptr, ptr {}, align 8", data, data_slot));
                    let elem_slot = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = getelementptr {}, ptr {}, i64 {}",
                        elem_slot, elem_ir, data, idx64
                    ));
                    self.emit_instr(format!(
                        "store {} {}, ptr {}, align {}",
                        elem_ir, coerced, elem_slot, elem_align
                    ));
                }
                Statement::ForEach {
                    name,
                    iterable,
                    body,
                    ..
                } => {
                    self.emit_foreach(name, iterable, body)?;
                }
                Statement::Expression(expression @ Expression::Call { .. }) => {
                    self.emit_call(expression, None)?;
                }
                Statement::FieldAssign {
                    name, field, value, ..
                } => {
                    let Some((var_ty, ptr)) = self.locals.get(name).cloned() else {
                        return Err(unsupported(
                            self.function,
                            format!("field assign to unknown variable '{name}'"),
                        ));
                    };
                    let Type::Record(record_idx) = var_ty else {
                        return Err(unsupported(
                            self.function,
                            format!("field assign on non-record variable '{name}'"),
                        ));
                    };
                    let record = self
                        ._program
                        .records
                        .get(record_idx)
                        .ok_or_else(|| {
                            unsupported(self.function, format!("unknown record index {record_idx}"))
                        })?
                        .clone();
                    let (field_idx, field_def) = record
                        .fields
                        .iter()
                        .enumerate()
                        .find(|(_, f)| f.name == *field)
                        .ok_or_else(|| {
                            unsupported(self.function, format!("unknown field '{field}'"))
                        })?;
                    let field_def_ty = field_def.ty;
                    let mut offset: usize = 0;
                    for f in &record.fields[..field_idx] {
                        offset += align_of(f.ty).max(8);
                    }
                    let field_ir = llvm_type(field_def_ty).map_err(|_| {
                        unsupported(self.function, "unsupported field type".to_string())
                    })?;
                    let field_align = align_of(field_def_ty);
                    let obj_ptr = self.fresh_temp();
                    self.emit_instr(format!("{} = load ptr, ptr {}, align 8", obj_ptr, ptr));
                    let field_ptr = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = getelementptr i8, ptr {}, i64 {}",
                        field_ptr, obj_ptr, offset
                    ));
                    let (val, val_ty) = self.emit_expression(value, Some(field_def_ty))?;
                    let coerced = self.coerce_to_type(val, val_ty, field_def_ty)?;
                    self.emit_instr(format!(
                        "store {} {}, ptr {}, align {}",
                        field_ir, coerced, field_ptr, field_align
                    ));
                }
                Statement::Match { value, arms, .. } => {
                    let (match_val, match_ty) = self.emit_expression(value, None)?;
                    let Type::Enum(enum_idx) = match_ty else {
                        return Err(unsupported(
                            self.function,
                            "match only supported on enum types in native code".to_string(),
                        ));
                    };
                    let enum_def = self
                        ._program
                        .enums
                        .get(enum_idx)
                        .ok_or_else(|| {
                            unsupported(self.function, format!("unknown enum index {enum_idx}"))
                        })?
                        .clone();
                    let tag = self.fresh_temp();
                    self.emit_instr(format!("{} = load i32, ptr {}, align 4", tag, match_val));
                    let merge_block = self.fresh_block("match.merge");
                    let default_block = self.fresh_block("match.default");
                    let mut arm_blocks: Vec<String> = Vec::new();
                    for arm in arms.iter() {
                        let blk = self.fresh_block(&format!("match.arm.{}", arm.variant));
                        arm_blocks.push(blk);
                    }
                    let mut switch_cases = String::new();
                    for (i, arm) in arms.iter().enumerate() {
                        let variant_idx = enum_def
                            .variants
                            .iter()
                            .position(|v| v.name == arm.variant)
                            .ok_or_else(|| {
                                unsupported(
                                    self.function,
                                    format!("unknown enum variant '{}'", arm.variant),
                                )
                            })?;
                        switch_cases
                            .push_str(&format!("i32 {}, label %{} ", variant_idx, arm_blocks[i]));
                    }
                    self.emit_terminator(format!(
                        "switch i32 {}, label %{} [{}]",
                        tag,
                        default_block,
                        switch_cases.trim()
                    ));
                    for (i, arm) in arms.iter().enumerate() {
                        self.set_block(arm_blocks[i].clone());
                        let variant_idx = enum_def
                            .variants
                            .iter()
                            .position(|v| v.name == arm.variant)
                            .unwrap();
                        let variant_def = &enum_def.variants[variant_idx];
                        for (bi, binding_name) in arm.bindings.iter().enumerate() {
                            if bi < variant_def.fields.len() {
                                let bty = variant_def.fields[bi];
                                if let Ok(bty_ir) = llvm_type(bty) {
                                    let bty_align = align_of(bty);
                                    let boffset: usize = 8 + bi * 8;
                                    let field_ptr = self.fresh_temp();
                                    self.emit_instr(format!(
                                        "{} = getelementptr i8, ptr {}, i64 {}",
                                        field_ptr, match_val, boffset
                                    ));
                                    let bval = self.fresh_temp();
                                    self.emit_instr(format!(
                                        "{} = load {}, ptr {}, align {}",
                                        bval, bty_ir, field_ptr, bty_align
                                    ));
                                    let balloca = self.fresh_temp();
                                    self.emit_instr(format!(
                                        "{} = alloca {}, align {}",
                                        balloca, bty_ir, bty_align
                                    ));
                                    self.emit_instr(format!(
                                        "store {} {}, ptr {}, align {}",
                                        bty_ir, bval, balloca, bty_align
                                    ));
                                    self.locals.insert(binding_name.clone(), (bty, balloca));
                                }
                            }
                        }
                        let arm_terminated = self.emit_statements(&arm.body)?;
                        for binding_name in arm.bindings.iter() {
                            self.locals.remove(binding_name);
                        }
                        if !arm_terminated {
                            self.emit_terminator(format!("br label %{}", merge_block));
                        }
                    }
                    self.set_block(default_block);
                    self.emit_terminator("unreachable".to_string());
                    self.set_block(merge_block);
                }
                _ => {
                    return Err(unsupported(
                        self.function,
                        "this statement variant is not yet lowered to native".to_string(),
                    ));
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
        self.emit_terminator(format!(
            "br i1 {}, label %{}, label %{}",
            cond, body_block, exit_block
        ));

        self.set_block(body_block.clone());
        self.loops.push(LoopLabels {
            break_label: exit_block.clone(),
            continue_label: cond_block.clone(),
        });
        let body_terminated = self.emit_statements(body)?;
        self.loops.pop();
        if !body_terminated {
            self.emit_terminator(format!("br label %{}", cond_block));
        }

        self.set_block(exit_block);
        Ok(())
    }

    fn emit_for(
        &mut self,
        name: &str,
        start: &Expression,
        end: &Expression,
        body: &[Statement],
    ) -> Result<(), String> {
        if self.locals.contains_key(name) {
            return Err(unsupported(
                self.function,
                format!("shadowing loop variable '{name}' is not yet lowered"),
            ));
        }
        let (start_val, start_ty) = self.emit_expression(start, None)?;
        if !start_ty.is_integer() {
            return Err(unsupported(
                self.function,
                "range bounds must have an integer type".to_string(),
            ));
        }
        let (end_val, end_ty) = self.emit_expression(end, Some(start_ty))?;
        if end_ty != start_ty {
            return Err(unsupported(
                self.function,
                "range bounds have different integer types".to_string(),
            ));
        }

        let ty_ir = llvm_type(start_ty).unwrap();
        let iter_alloca = self.fresh_temp();
        self.emit_instr(format!(
            "{} = alloca {}, align {}",
            iter_alloca,
            ty_ir,
            align_of(start_ty)
        ));
        let coerced_start = self.coerce_to_type(start_val, start_ty, start_ty)?;
        self.emit_instr(format!(
            "store {} {}, ptr {}, align {}",
            ty_ir,
            coerced_start,
            iter_alloca,
            align_of(start_ty)
        ));
        // Loop var visible in body; we track as local pointing to alloca
        let prev = self
            .locals
            .insert(name.to_string(), (start_ty, iter_alloca.clone()));

        let cond_block = self.fresh_block("for.cond");
        let body_block = self.fresh_block("for.body");
        let inc_block = self.fresh_block("for.inc");
        let exit_block = self.fresh_block("for.exit");

        self.emit_terminator(format!("br label %{}", cond_block));

        self.set_block(cond_block.clone());
        let cur = self.fresh_temp();
        self.emit_instr(format!(
            "{} = load {}, ptr {}, align {}",
            cur,
            ty_ir,
            iter_alloca,
            align_of(start_ty)
        ));
        let cmp = self.fresh_temp();
        let pred = if start_ty.is_signed_integer() {
            "icmp slt"
        } else {
            "icmp ult"
        };
        let coerced_end = self.coerce_to_type(end_val, end_ty, start_ty)?;
        self.emit_instr(format!(
            "{} = {} {} {}, {}",
            cmp, pred, ty_ir, cur, coerced_end
        ));
        self.emit_terminator(format!(
            "br i1 {}, label %{}, label %{}",
            cmp, body_block, exit_block
        ));

        self.set_block(body_block.clone());
        self.loops.push(LoopLabels {
            break_label: exit_block.clone(),
            continue_label: inc_block.clone(),
        });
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
            return Err(unsupported(
                self.function,
                format!("loop iteration value '{name}' is unavailable"),
            ));
        };
        if var_ty != ty || !ty.is_integer() {
            return Err(unsupported(
                self.function,
                format!("loop iteration value '{name}' has invalid type"),
            ));
        }
        let ty_ir = llvm_type(ty).unwrap();
        let cur = self.fresh_temp();
        self.emit_instr(format!(
            "{} = load {}, ptr {}, align {}",
            cur,
            ty_ir,
            ptr,
            align_of(ty)
        ));
        let (next, overflowed) = self.emit_checked_add(cur, "1".to_string(), ty, false)?;
        self.emit_overflow_trap(overflowed, "INTEGER_OVERFLOW")?;
        self.emit_instr(format!(
            "store {} {}, ptr {}, align {}",
            ty_ir,
            next,
            ptr,
            align_of(ty)
        ));
        Ok(())
    }

    fn emit_foreach(
        &mut self,
        name: &str,
        iterable: &Expression,
        body: &[Statement],
    ) -> Result<(), String> {
        if self.locals.contains_key(name) {
            return Err(unsupported(
                self.function,
                format!("shadowing loop variable '{name}' is not yet lowered"),
            ));
        }
        let (hdr, iter_ty) = self.emit_expression(iterable, None)?;
        let Type::List(elem) = iter_ty else {
            return Err(unsupported(
                self.function,
                format!("foreach requires a list, got {}", iter_ty.display()),
            ));
        };
        let elem_ty = elem.ty();
        let elem_ir = llvm_type(elem_ty).map_err(|_| {
            unsupported(
                self.function,
                "unsupported foreach element type".to_string(),
            )
        })?;
        let elem_align = align_of(elem_ty);

        let len64 = self.fresh_temp();
        self.emit_instr(format!("{} = load i64, ptr {}, align 8", len64, hdr));
        let data_slot = self.fresh_temp();
        self.emit_instr(format!(
            "{} = getelementptr i8, ptr {}, i64 16",
            data_slot, hdr
        ));
        let data = self.fresh_temp();
        self.emit_instr(format!("{} = load ptr, ptr {}, align 8", data, data_slot));

        let idx_alloca = self.fresh_temp();
        self.emit_instr(format!("{} = alloca i64, align 8", idx_alloca));
        self.emit_instr(format!("store i64 0, ptr {}, align 8", idx_alloca));

        let elem_alloca = self.fresh_temp();
        self.emit_instr(format!(
            "{} = alloca {}, align {}",
            elem_alloca, elem_ir, elem_align
        ));
        let prev = self
            .locals
            .insert(name.to_string(), (elem_ty, elem_alloca.clone()));

        let cond_block = self.fresh_block("foreach.cond");
        let body_block = self.fresh_block("foreach.body");
        let inc_block = self.fresh_block("foreach.inc");
        let exit_block = self.fresh_block("foreach.exit");

        self.emit_terminator(format!("br label %{}", cond_block));

        self.set_block(cond_block.clone());
        let cur_i = self.fresh_temp();
        self.emit_instr(format!("{} = load i64, ptr {}, align 8", cur_i, idx_alloca));
        let cmp = self.fresh_temp();
        self.emit_instr(format!("{} = icmp slt i64 {}, {}", cmp, cur_i, len64));
        self.emit_terminator(format!(
            "br i1 {}, label %{}, label %{}",
            cmp, body_block, exit_block
        ));

        self.set_block(body_block.clone());
        let slot = self.fresh_temp();
        self.emit_instr(format!(
            "{} = getelementptr {}, ptr {}, i64 {}",
            slot, elem_ir, data, cur_i
        ));
        let elem_val = self.fresh_temp();
        self.emit_instr(format!(
            "{} = load {}, ptr {}, align {}",
            elem_val, elem_ir, slot, elem_align
        ));
        self.emit_instr(format!(
            "store {} {}, ptr {}, align {}",
            elem_ir, elem_val, elem_alloca, elem_align
        ));

        self.loops.push(LoopLabels {
            break_label: exit_block.clone(),
            continue_label: inc_block.clone(),
        });
        let body_terminated = self.emit_statements(body)?;
        self.loops.pop();
        if !body_terminated {
            self.emit_terminator(format!("br label %{}", inc_block));
        }

        self.set_block(inc_block.clone());
        let i2 = self.fresh_temp();
        self.emit_instr(format!("{} = load i64, ptr {}, align 8", i2, idx_alloca));
        let i_next = self.fresh_temp();
        self.emit_instr(format!("{} = add nsw i64 {}, 1", i_next, i2));
        self.emit_instr(format!("store i64 {}, ptr {}, align 8", i_next, idx_alloca));
        self.emit_terminator(format!("br label %{}", cond_block));

        self.set_block(exit_block);
        if let Some(prev_binding) = prev {
            self.locals.insert(name.to_string(), prev_binding);
        } else {
            self.locals.remove(name);
        }
        Ok(())
    }
}
impl<'a> Codegen<'a> {
    fn emit_expression(
        &mut self,
        expression: &Expression,
        expected: Option<Type>,
    ) -> Result<(String, Type), String> {
        match expression {
            Expression::Integer(value, _) => {
                let ty = match expected {
                    Some(ty) if ty.is_integer() => ty,
                    Some(_) => {
                        return Err(unsupported(
                            self.function,
                            "integer literal has a non-integer native type".to_string(),
                        ))
                    }
                    None => {
                        if i32::try_from(*value).is_ok() {
                            Type::I32
                        } else {
                            Type::I64
                        }
                    }
                };
                if !super::integer_fits(*value, ty) {
                    return Err(unsupported(
                        self.function,
                        format!("integer literal does not fit {}", ty.display()),
                    ));
                }
                let val = format_i128(*value, ty);
                Ok((val, ty))
            }
            Expression::Float(value, _) => {
                let ty = match expected {
                    Some(Type::F32) => Type::F32,
                    Some(Type::F64) | None => Type::F64,
                    Some(_) => {
                        return Err(unsupported(
                            self.function,
                            "floating-point literal has a non-float native type".to_string(),
                        ))
                    }
                };
                if ty == Type::F32 {
                    let v = *value as f32;
                    if !v.is_finite() {
                        return Err(unsupported(
                            self.function,
                            "floating-point literal is outside lx_f32".to_string(),
                        ));
                    }
                    Ok((format_float_f32(v), Type::F32))
                } else {
                    if !value.is_finite() {
                        return Err(unsupported(
                            self.function,
                            "floating-point literal is not finite".to_string(),
                        ));
                    }
                    Ok((format_float_f64(*value), Type::F64))
                }
            }
            Expression::Boolean(value, _) => {
                if expected.is_some_and(|t| t != Type::Bool) {
                    return Err(unsupported(
                        self.function,
                        "boolean literal has a non-boolean native type".to_string(),
                    ));
                }
                Ok((
                    if *value {
                        "1".to_string()
                    } else {
                        "0".to_string()
                    },
                    Type::Bool,
                ))
            }
            Expression::Variable(name, _) => {
                let Some((ty, ptr)) = self.locals.get(name).cloned() else {
                    return Err(unsupported(
                        self.function,
                        format!("variable '{name}' is not available in native code"),
                    ));
                };
                if expected.is_some_and(|e| e != ty) {
                    return Err(unsupported(
                        self.function,
                        "native value type mismatch".to_string(),
                    ));
                }
                let ty_ir = llvm_type(ty).unwrap();
                let tmp = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = load {}, ptr {}, align {}",
                    tmp,
                    ty_ir,
                    ptr,
                    align_of(ty)
                ));
                Ok((tmp, ty))
            }
            Expression::Unary {
                operator, operand, ..
            } => match operator {
                UnaryOperator::Not => {
                    let (val, ty) = self.emit_expression(operand, Some(Type::Bool))?;
                    if ty != Type::Bool {
                        return Err(unsupported(
                            self.function,
                            "logical not requires boolean".to_string(),
                        ));
                    }
                    let b = self.coerce_to_bool(val, ty)?;
                    let tmp = self.fresh_temp();
                    self.emit_instr(format!("{} = xor i1 {}, true", tmp, b));
                    Ok((tmp, Type::Bool))
                }
                UnaryOperator::Negate => {
                    let exp = expected
                        .filter(|t| t.is_signed_integer() || matches!(t, Type::F32 | Type::F64));
                    let (val, ty) = self.emit_expression(operand, exp)?;
                    if ty.is_signed_integer() {
                        let ty_ir = llvm_type(ty).unwrap();
                        let min_val = match ty {
                            Type::I32 => i32::MIN as i128,
                            Type::I64 => i64::MIN as i128,
                            _ => 0,
                        };
                        let is_min = self.fresh_temp();
                        self.emit_instr(format!(
                            "{} = icmp eq {} {}, {}",
                            is_min,
                            ty_ir,
                            val,
                            format_i128(min_val, ty)
                        ));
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
                        Err(unsupported(
                            self.function,
                            "only signed integers and floats can be negated".to_string(),
                        ))
                    }
                }
            },
            Expression::Binary {
                left,
                operator,
                right,
                ..
            } => {
                if matches!(operator, BinaryOperator::And | BinaryOperator::Or) {
                    return self.emit_short_circuit(left, *operator, right);
                }
                let left_expected = match operator {
                    BinaryOperator::Add
                    | BinaryOperator::Subtract
                    | BinaryOperator::Multiply
                    | BinaryOperator::Divide
                    | BinaryOperator::Remainder => expected.filter(|t| t.is_number()),
                    _ => None,
                };
                let (l, lt) = self.emit_expression(left, left_expected)?;
                let (r, rt) = self.emit_expression(right, Some(lt))?;
                if lt != rt {
                    return Err(unsupported(
                        self.function,
                        "binary operands have different native types".to_string(),
                    ));
                }
                self.emit_binary(l, *operator, r, lt)
            }
            Expression::Call { .. } => {
                let result = self.emit_call(expression, expected)?;
                result.ok_or_else(|| {
                    unsupported(
                        self.function,
                        "void function calls cannot be used as values".to_string(),
                    )
                })
            }
            Expression::String(value, _) => {
                let sym = self.intern_string(value);
                Ok((sym, Type::Str))
            }
            Expression::List(items, _) => {
                let expected_elem = match expected {
                    Some(Type::List(et)) => Some(et),
                    Some(_) => {
                        return Err(unsupported(
                            self.function,
                            "list literal has non-list expected type".to_string(),
                        ))
                    }
                    None => None,
                };
                if items.is_empty() && expected_elem.is_none() {
                    return Err(unsupported(
                        self.function,
                        "empty list literal without type annotation is not supported".to_string(),
                    ));
                }
                let mut evaluated = Vec::with_capacity(items.len());
                let mut resolved_elem = expected_elem;
                for item in items {
                    let exp_ty = resolved_elem.clone().map(|e| e.ty());
                    let (val, ty) = self.emit_expression(item, exp_ty)?;
                    if resolved_elem.is_none() {
                        resolved_elem = ElementType::from_type(ty);
                    }
                    let elem = resolved_elem.clone().ok_or_else(|| {
                        unsupported(
                            self.function,
                            format!("unsupported list element type {}", ty.display()),
                        )
                    })?;
                    let coerced = self.coerce_to_type(val, ty, elem.ty())?;
                    evaluated.push(coerced);
                }
                let elem = resolved_elem.unwrap();
                let elem_ty = elem.ty();
                let elem_ir = llvm_type(elem_ty).map_err(|_| {
                    unsupported(self.function, "unsupported list element type".to_string())
                })?;
                let elem_align = align_of(elem_ty);
                let elem_size = elem_byte_size(elem.clone());

                self.externs.insert("declare ptr @malloc(i64)".to_string());
                let hdr = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 24)", hdr));
                let len = evaluated.len();
                let cap = len.max(4);
                let data_bytes = cap * elem_size;
                let data = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 {})", data, data_bytes));

                self.emit_instr(format!("store i64 {}, ptr {}, align 8", len, hdr));
                let cap_slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 8",
                    cap_slot, hdr
                ));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", cap, cap_slot));
                let data_slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 16",
                    data_slot, hdr
                ));
                self.emit_instr(format!("store ptr {}, ptr {}, align 8", data, data_slot));

                for (i, val) in evaluated.into_iter().enumerate() {
                    let slot = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = getelementptr {}, ptr {}, i64 {}",
                        slot, elem_ir, data, i
                    ));
                    self.emit_instr(format!(
                        "store {} {}, ptr {}, align {}",
                        elem_ir, val, slot, elem_align
                    ));
                }
                Ok((hdr, Type::List(elem)))
            }
            Expression::Index { list, index, .. } => {
                let (hdr, list_ty) = self.emit_expression(list, None)?;
                let Type::List(elem) = list_ty else {
                    return Err(unsupported(
                        self.function,
                        format!(
                            "native indexing only supports lists, got {}",
                            list_ty.display()
                        ),
                    ));
                };
                let elem_ty = elem.ty();
                let elem_ir = llvm_type(elem_ty).map_err(|_| {
                    unsupported(self.function, "unsupported list element type".to_string())
                })?;
                let elem_align = align_of(elem_ty);
                let (idx_val, idx_ty) = self.emit_expression(index, None)?;
                let idx32 = self.emit_to_i32(idx_val, idx_ty)?;
                let idx64 = self.fresh_temp();
                self.emit_instr(format!("{} = sext i32 {} to i64", idx64, idx32));
                let data_slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 16",
                    data_slot, hdr
                ));
                let data = self.fresh_temp();
                self.emit_instr(format!("{} = load ptr, ptr {}, align 8", data, data_slot));
                let slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr {}, ptr {}, i64 {}",
                    slot, elem_ir, data, idx64
                ));
                let out = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = load {}, ptr {}, align {}",
                    out, elem_ir, slot, elem_align
                ));
                Ok((out, elem_ty))
            }
            Expression::Field { object, field, .. } => {
                let (obj_ptr, obj_ty) = self.emit_expression(object, None)?;
                let Type::Record(record_idx) = obj_ty else {
                    return Err(unsupported(
                        self.function,
                        format!("field access on non-record type {}", obj_ty.display()),
                    ));
                };
                let record = self
                    ._program
                    .records
                    .get(record_idx)
                    .ok_or_else(|| {
                        unsupported(self.function, format!("unknown record index {record_idx}"))
                    })?
                    .clone();
                let (field_idx, field_def) = record
                    .fields
                    .iter()
                    .enumerate()
                    .find(|(_, f)| &f.name == field)
                    .ok_or_else(|| {
                        unsupported(self.function, format!("unknown field '{field}'"))
                    })?;
                let field_def_ty = field_def.ty;
                let mut offset: usize = 0;
                for f in &record.fields[..field_idx] {
                    offset += align_of(f.ty).max(8);
                }
                let field_ir = llvm_type(field_def_ty).map_err(|_| {
                    unsupported(self.function, "unsupported field type".to_string())
                })?;
                let field_align = align_of(field_def_ty);
                let field_ptr = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 {}",
                    field_ptr, obj_ptr, offset
                ));
                let val = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = load {}, ptr {}, align {}",
                    val, field_ir, field_ptr, field_align
                ));
                Ok((val, field_def_ty))
            }
            Expression::Map(pairs, _) => {
                let expected_elem = match expected {
                    Some(Type::Map(et)) => Some(et),
                    Some(_) => {
                        return Err(unsupported(
                            self.function,
                            "map literal has non-map expected type".to_string(),
                        ))
                    }
                    None => None,
                };
                let n = pairs.len();
                self.externs.insert("declare ptr @malloc(i64)".to_string());
                let hdr = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 32)", hdr));
                let cap = n.max(4) as i64;
                let keys_bytes = cap * 8;
                let keys_arr = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 {})", keys_arr, keys_bytes));
                let vals_arr = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 {})", vals_arr, keys_bytes));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", n, hdr));
                let cap_slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 8",
                    cap_slot, hdr
                ));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", cap, cap_slot));
                let keys_slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 16",
                    keys_slot, hdr
                ));
                self.emit_instr(format!("store ptr {}, ptr {}, align 8", keys_arr, keys_slot));
                let vals_slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 24",
                    vals_slot, hdr
                ));
                self.emit_instr(format!("store ptr {}, ptr {}, align 8", vals_arr, vals_slot));

                let mut resolved_elem = expected_elem;
                for (i, (key_expr, val_expr)) in pairs.iter().enumerate() {
                    let (k, _) = self.emit_expression(key_expr, Some(Type::Str))?;
                    let ks = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = getelementptr ptr, ptr {}, i64 {}",
                        ks, keys_arr, i
                    ));
                    self.emit_instr(format!("store ptr {}, ptr {}, align 8", k, ks));
                    let exp_val_ty = resolved_elem.as_ref().map(|e| e.ty());
                    let (v, vty) = self.emit_expression(val_expr, exp_val_ty)?;
                    if resolved_elem.is_none() {
                        resolved_elem = ElementType::from_type(vty);
                    }
                    let vstore = if vty == Type::I32 || vty == Type::U32 {
                        let ext = self.fresh_temp();
                        self.emit_instr(format!("{} = sext i32 {} to i64", ext, v));
                        ext
                    } else if vty == Type::F32 {
                        let fpext = self.fresh_temp();
                        self.emit_instr(format!("{} = fpext float {} to double", fpext, v));
                        let bc = self.fresh_temp();
                        self.emit_instr(format!("{} = bitcast double {} to i64", bc, fpext));
                        bc
                    } else if vty == Type::Bool {
                        let ext = self.fresh_temp();
                        self.emit_instr(format!("{} = zext i1 {} to i64", ext, v));
                        ext
                    } else if vty == Type::F64 {
                        let bc = self.fresh_temp();
                        self.emit_instr(format!("{} = bitcast double {} to i64", bc, v));
                        bc
                    } else if matches!(
                        vty,
                        Type::Str | Type::List(_) | Type::Map(_) | Type::Record(_) | Type::Enum(_)
                    ) {
                        let pi = self.fresh_temp();
                        self.emit_instr(format!("{} = ptrtoint ptr {} to i64", pi, v));
                        pi
                    } else {
                        v
                    };
                    let vs = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = getelementptr i64, ptr {}, i64 {}",
                        vs, vals_arr, i
                    ));
                    self.emit_instr(format!("store i64 {}, ptr {}, align 8", vstore, vs));
                }
                let elem_ty = resolved_elem.unwrap_or(ElementType::Str);
                Ok((hdr, Type::Map(elem_ty)))
            }
            Expression::EnumVariant {
                enum_name,
                variant,
                arguments,
                ..
            } => {
                let enum_idx = self
                    ._program
                    .enums
                    .iter()
                    .position(|e| &e.name == enum_name)
                    .ok_or_else(|| {
                        unsupported(self.function, format!("unknown enum '{enum_name}'"))
                    })?;
                let enum_def = self._program.enums.get(enum_idx).unwrap().clone();
                let variant_idx = enum_def
                    .variants
                    .iter()
                    .position(|v| &v.name == variant)
                    .ok_or_else(|| {
                        unsupported(
                            self.function,
                            format!("unknown variant '{variant}' of enum '{enum_name}'"),
                        )
                    })?;
                let payload_size = arguments.len() * 8;
                let total_size = 8 + payload_size;
                self.externs.insert("declare ptr @malloc(i64)".to_string());
                let ptr = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 {})", ptr, total_size.max(8)));
                self.emit_instr(format!("store i32 {}, ptr {}, align 4", variant_idx, ptr));
                for (i, arg) in arguments.iter().enumerate() {
                    let (av, aty) = self.emit_expression(arg, None)?;
                    let aoffset = 8 + i * 8;
                    let aptr = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = getelementptr i8, ptr {}, i64 {}",
                        aptr, ptr, aoffset
                    ));
                    if let Ok(aty_ir) = llvm_type(aty) {
                        let aalign = align_of(aty);
                        self.emit_instr(format!(
                            "store {} {}, ptr {}, align {}",
                            aty_ir, av, aptr, aalign
                        ));
                    }
                }
                Ok((ptr, Type::Enum(enum_idx)))
            }
            Expression::Await(_, _)
            | Expression::Spawn(_, _)
            | Expression::ChanNew(_, _)
            | Expression::ChanRecv(_, _)
            | Expression::ChanSend { .. } => Err(unsupported(
                self.function,
                "concurrency (spawn/await/chan) is not yet lowered to native — use interpreter mode"
                    .to_string(),
            )),
            _ => Err(unsupported(
                self.function,
                "expression variant is not yet lowered".to_string(),
            )),
        }
    }
}
impl<'a> Codegen<'a> {
    fn emit_short_circuit(
        &mut self,
        left: &Expression,
        operator: BinaryOperator,
        right: &Expression,
    ) -> Result<(String, Type), String> {
        let (lval, lty) = self.emit_expression(left, Some(Type::Bool))?;
        if lty != Type::Bool {
            return Err(unsupported(
                self.function,
                "logical operator requires boolean operands".to_string(),
            ));
        }
        let lbool = self.coerce_to_bool(lval, lty)?;

        let rhs_block = self.fresh_block(if matches!(operator, BinaryOperator::And) {
            "and.rhs"
        } else {
            "or.rhs"
        });
        let merge_block = self.fresh_block(if matches!(operator, BinaryOperator::And) {
            "and.merge"
        } else {
            "or.merge"
        });
        let result_ptr = self.fresh_temp();
        self.emit_instr(format!("{} = alloca i1, align 1", result_ptr));

        match operator {
            BinaryOperator::And => {
                self.emit_instr(format!("store i1 false, ptr {}, align 1", result_ptr));
                self.emit_terminator(format!(
                    "br i1 {}, label %{}, label %{}",
                    lbool, rhs_block, merge_block
                ));
            }
            BinaryOperator::Or => {
                self.emit_instr(format!("store i1 true, ptr {}, align 1", result_ptr));
                self.emit_terminator(format!(
                    "br i1 {}, label %{}, label %{}",
                    lbool, merge_block, rhs_block
                ));
            }
            _ => {
                return Err(unsupported(
                    self.function,
                    "expected a short-circuit logical operator".to_string(),
                ))
            }
        }

        self.set_block(rhs_block.clone());
        let (rval, rty) = self.emit_expression(right, Some(Type::Bool))?;
        if rty != Type::Bool {
            return Err(unsupported(
                self.function,
                "logical operator requires boolean operands".to_string(),
            ));
        }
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
        Err(unsupported(
            self.function,
            "expected boolean condition".to_string(),
        ))
    }

    fn coerce_to_type(&mut self, val: String, from: Type, to: Type) -> Result<String, String> {
        if from == to {
            return Ok(val);
        }
        Err(unsupported(
            self.function,
            format!(
                "native value type mismatch: {} -> {}",
                from.display(),
                to.display()
            ),
        ))
    }
}
impl<'a> Codegen<'a> {
    fn emit_binary(
        &mut self,
        left: String,
        operator: BinaryOperator,
        right: String,
        ty: Type,
    ) -> Result<(String, Type), String> {
        match operator {
            BinaryOperator::Equal
            | BinaryOperator::NotEqual
            | BinaryOperator::Less
            | BinaryOperator::LessEqual
            | BinaryOperator::Greater
            | BinaryOperator::GreaterEqual => {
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
                    self.emit_instr(format!(
                        "{} = fcmp {} {} {}, {}",
                        tmp, pred, ty_ir, left, right
                    ));
                    return Ok((tmp, Type::Bool));
                }
                if ty == Type::Str {
                    self.externs
                        .insert("declare i32 @strcmp(ptr noundef, ptr noundef)".to_string());
                    let cmp = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = call i32 @strcmp(ptr {}, ptr {})",
                        cmp, left, right
                    ));
                    let tmp = self.fresh_temp();
                    let (pred, rhs) = match operator {
                        BinaryOperator::Equal => ("eq", "0"),
                        BinaryOperator::NotEqual => ("ne", "0"),
                        BinaryOperator::Less => ("slt", "0"),
                        BinaryOperator::LessEqual => ("sle", "0"),
                        BinaryOperator::Greater => ("sgt", "0"),
                        BinaryOperator::GreaterEqual => ("sge", "0"),
                        _ => unreachable!(),
                    };
                    self.emit_instr(format!("{} = icmp {} i32 {}, {}", tmp, pred, cmp, rhs));
                    return Ok((tmp, Type::Bool));
                }
                if !ty.is_integer() && ty != Type::Bool {
                    return Err(unsupported(
                        self.function,
                        "native comparison type is not supported".to_string(),
                    ));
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
                self.emit_instr(format!(
                    "{} = icmp {} {} {}, {}",
                    tmp, pred, ty_ir, left, right
                ));
                Ok((tmp, Type::Bool))
            }
            BinaryOperator::Add
            | BinaryOperator::Subtract
            | BinaryOperator::Multiply
            | BinaryOperator::Divide
            | BinaryOperator::Remainder => {
                if matches!(ty, Type::F32 | Type::F64) {
                    return self.emit_float_arith(left, operator, right, ty);
                }
                if ty == Type::Str {
                    return self.emit_str_arith(left, operator, right);
                }
                if !ty.is_integer() {
                    return Err(unsupported(
                        self.function,
                        "native arithmetic currently requires integer or float operands"
                            .to_string(),
                    ));
                }
                self.emit_int_arith(left, operator, right, ty)
            }
            BinaryOperator::And | BinaryOperator::Or | BinaryOperator::NullCoalesce => {
                Err(unsupported(
                    self.function,
                    "short-circuit operators handled separately".to_string(),
                ))
            }
        }
    }

    fn emit_float_arith(
        &mut self,
        left: String,
        operator: BinaryOperator,
        right: String,
        ty: Type,
    ) -> Result<(String, Type), String> {
        let ty_ir = llvm_type(ty).unwrap();
        match operator {
            BinaryOperator::Add => {
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = fadd {} {}, {}", t, ty_ir, left, right));
                self.emit_finite_check(&t, ty)?;
                Ok((t, ty))
            }
            BinaryOperator::Subtract => {
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = fsub {} {}, {}", t, ty_ir, left, right));
                self.emit_finite_check(&t, ty)?;
                Ok((t, ty))
            }
            BinaryOperator::Multiply => {
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = fmul {} {}, {}", t, ty_ir, left, right));
                self.emit_finite_check(&t, ty)?;
                Ok((t, ty))
            }
            BinaryOperator::Divide => {
                let zero = if ty == Type::F32 {
                    "0.000000e+00".to_string()
                } else {
                    "0.000000e+00".to_string()
                };
                let is_zero = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = fcmp oeq {} {}, {}",
                    is_zero, ty_ir, right, zero
                ));
                self.emit_trap_if(is_zero, "INTEGER_DIVISION_BY_ZERO")?;
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = fdiv {} {}, {}", t, ty_ir, left, right));
                self.emit_finite_check(&t, ty)?;
                Ok((t, ty))
            }
            BinaryOperator::Remainder => {
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = frem {} {}, {}", t, ty_ir, left, right));
                self.emit_finite_check(&t, ty)?;
                Ok((t, ty))
            }
            _ => Err(unsupported(
                self.function,
                "unsupported floating-point operator".to_string(),
            )),
        }
    }
}
impl<'a> Codegen<'a> {
    fn emit_int_arith(
        &mut self,
        left: String,
        operator: BinaryOperator,
        right: String,
        ty: Type,
    ) -> Result<(String, Type), String> {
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
                    let min_val = match ty {
                        Type::I32 => i32::MIN as i128,
                        Type::I64 => i64::MIN as i128,
                        _ => 0,
                    };
                    let is_min = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = icmp eq {} {}, {}",
                        is_min,
                        ty_ir,
                        left,
                        format_i128(min_val, ty)
                    ));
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
                    let min_val = match ty {
                        Type::I32 => i32::MIN as i128,
                        Type::I64 => i64::MIN as i128,
                        _ => 0,
                    };
                    let is_min = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = icmp eq {} {}, {}",
                        is_min,
                        ty_ir,
                        left,
                        format_i128(min_val, ty)
                    ));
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
            _ => Err(unsupported(
                self.function,
                "unsupported integer operator".to_string(),
            )),
        }
    }

    fn emit_checked_add(
        &mut self,
        left: String,
        right: String,
        ty: Type,
        signed: bool,
    ) -> Result<(String, String), String> {
        self.emit_checked_binop("add", left, right, ty, signed)
    }
    fn emit_checked_sub(
        &mut self,
        left: String,
        right: String,
        ty: Type,
        signed: bool,
    ) -> Result<(String, String), String> {
        self.emit_checked_binop("sub", left, right, ty, signed)
    }
    fn emit_checked_mul(
        &mut self,
        left: String,
        right: String,
        ty: Type,
        signed: bool,
    ) -> Result<(String, String), String> {
        self.emit_checked_binop("mul", left, right, ty, signed)
    }
    fn emit_checked_binop(
        &mut self,
        op: &str,
        left: String,
        right: String,
        ty: Type,
        signed: bool,
    ) -> Result<(String, String), String> {
        let ty_ir = llvm_type(ty).unwrap();
        let intrinsic = match (op, signed) {
            ("add", true) => "llvm.sadd.with.overflow",
            ("add", false) => "llvm.uadd.with.overflow",
            ("sub", true) => "llvm.ssub.with.overflow",
            ("sub", false) => "llvm.usub.with.overflow",
            ("mul", true) => "llvm.smul.with.overflow",
            ("mul", false) => "llvm.umul.with.overflow",
            _ => {
                return Err(unsupported(
                    self.function,
                    "unsupported overflow op".to_string(),
                ))
            }
        };
        let pair = self.fresh_temp();
        self.emit_instr(format!(
            "{} = call {{ {}, i1 }} @{}.{}({} {}, {} {})",
            pair, ty_ir, intrinsic, ty_ir, ty_ir, left, ty_ir, right
        ));
        let val = self.fresh_temp();
        self.emit_instr(format!(
            "{} = extractvalue {{ {}, i1 }} {}, 0",
            val, ty_ir, pair
        ));
        let ov = self.fresh_temp();
        self.emit_instr(format!(
            "{} = extractvalue {{ {}, i1 }} {}, 1",
            ov, ty_ir, pair
        ));
        Ok((val, ov))
    }
}
impl<'a> Codegen<'a> {
    fn emit_call(
        &mut self,
        expression: &Expression,
        expected: Option<Type>,
    ) -> Result<Option<(String, Type)>, String> {
        let Expression::Call {
            name, arguments, ..
        } = expression
        else {
            return Err(unsupported(
                self.function,
                "expected a function call expression".to_string(),
            ));
        };

        if let Some(target) = numeric_cast_target(name) {
            let (val, ty) = self.emit_numeric_cast(arguments, target, expected)?;
            return Ok(Some((val, ty)));
        }

        if let Some(builtin_res) = self.emit_builtin_call(name, arguments, expected)? {
            return Ok(builtin_res);
        }

        if let Some(record_idx) = self._program.records.iter().position(|r| r.name == *name) {
            let record = self._program.records[record_idx].clone();
            if arguments.len() != record.fields.len() {
                return Err(unsupported(
                    self.function,
                    format!("record '{name}' constructor has an invalid argument count"),
                ));
            }
            let total_size: usize = record
                .fields
                .iter()
                .map(|f| align_of(f.ty).max(8))
                .sum::<usize>()
                .max(8);
            self.externs.insert("declare ptr @malloc(i64)".to_string());
            let obj_ptr = self.fresh_temp();
            self.emit_instr(format!(
                "{} = call ptr @malloc(i64 {})",
                obj_ptr, total_size
            ));
            let mut offset: usize = 0;
            for (arg, field) in arguments.iter().zip(record.fields.iter()) {
                let (val, val_ty) = self.emit_expression(arg, Some(field.ty))?;
                let coerced = self.coerce_to_type(val, val_ty, field.ty)?;
                let field_ir = llvm_type(field.ty).map_err(|_| {
                    unsupported(self.function, "unsupported record field type".to_string())
                })?;
                let field_align = align_of(field.ty);
                let field_ptr = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 {}",
                    field_ptr, obj_ptr, offset
                ));
                self.emit_instr(format!(
                    "store {} {}, ptr {}, align {}",
                    field_ir, coerced, field_ptr, field_align
                ));
                offset += align_of(field.ty).max(8);
            }
            return Ok(Some((obj_ptr, Type::Record(record_idx))));
        }

        let Some(callee) = self.functions.get(name).cloned() else {
            return Err(unsupported(
                self.function,
                format!("built-in or unresolved call '{name}' is not yet lowered"),
            ));
        };
        if arguments.len() != callee.parameter_types.len() {
            return Err(unsupported(
                self.function,
                format!("call to '{name}' has an invalid argument count"),
            ));
        }

        let mut arg_vals = Vec::new();
        for (arg, param_ty) in arguments.iter().zip(callee.parameter_types.iter()) {
            let (v, t) = self.emit_expression(arg, Some(*param_ty))?;
            if t != *param_ty {
                return Err(unsupported(
                    self.function,
                    format!("argument type mismatch in call to '{name}'"),
                ));
            }
            let coerced = self.coerce_to_type(v, t, *param_ty)?;
            let ty_ir = llvm_type(*param_ty).unwrap();
            arg_vals.push(format!("{} {}", ty_ir, coerced));
        }

        if callee.return_type == Type::Void {
            self.emit_instr(format!(
                "call void @{}({})",
                sanitize_symbol(name),
                arg_vals.join(", ")
            ));
            Ok(None)
        } else {
            let ret_ir = llvm_type(callee.return_type).unwrap();
            let tmp = self.fresh_temp();
            self.emit_instr(format!(
                "{} = call {} @{}({})",
                tmp,
                ret_ir,
                sanitize_symbol(name),
                arg_vals.join(", ")
            ));
            Ok(Some((tmp, callee.return_type)))
        }
    }

    fn emit_numeric_cast(
        &mut self,
        arguments: &[Expression],
        target: Type,
        _expected: Option<Type>,
    ) -> Result<(String, Type), String> {
        let [argument] = arguments else {
            return Err(unsupported(
                self.function,
                "numeric casts require exactly one argument".to_string(),
            ));
        };
        let (value, source) = self.emit_expression(argument, None)?;
        if source.is_integer() && target.is_integer() {
            return self.emit_integer_cast(value, source, target);
        }
        if source.is_integer() && matches!(target, Type::F32 | Type::F64) {
            let to_ir = llvm_type(target).unwrap();
            let from_ir = llvm_type(source).unwrap();
            let op = if source.is_signed_integer() {
                "sitofp"
            } else {
                "uitofp"
            };
            let tmp = self.fresh_temp();
            self.emit_instr(format!(
                "{} = {} {} {} to {}",
                tmp, op, from_ir, value, to_ir
            ));
            self.emit_finite_check(&tmp, target)?;
            return Ok((tmp, target));
        }
        if matches!(source, Type::F32 | Type::F64) && matches!(target, Type::F32 | Type::F64) {
            let to_ir = llvm_type(target).unwrap();
            let from_ir = llvm_type(source).unwrap();
            let tmp = self.fresh_temp();
            let op = if source == Type::F32 && target == Type::F64 {
                "fpext"
            } else if source == Type::F64 && target == Type::F32 {
                "fptrunc"
            } else {
                ""
            };
            if op.is_empty() {
                return Ok((value, target));
            }
            self.emit_instr(format!(
                "{} = {} {} {} to {}",
                tmp, op, from_ir, value, to_ir
            ));
            self.emit_finite_check(&tmp, target)?;
            return Ok((tmp, target));
        }
        if matches!(source, Type::F32 | Type::F64) && target.is_integer() {
            return self.emit_float_to_int_cast(value, source, target);
        }
        Err(unsupported(
            self.function,
            format!("cannot cast {} to {}", source.display(), target.display()),
        ))
    }
}
impl<'a> Codegen<'a> {
    fn emit_integer_cast(
        &mut self,
        value: String,
        source: Type,
        target: Type,
    ) -> Result<(String, Type), String> {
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
                self.emit_instr(format!(
                    "{} = icmp sgt {} {}, {}",
                    above,
                    source_ir,
                    value,
                    format_i128(max, source)
                ));
                let below = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = icmp slt {} {}, {}",
                    below,
                    source_ir,
                    value,
                    format_i128(min, source)
                ));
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
                    self.emit_instr(format!(
                        "{} = icmp ugt {} {}, {}",
                        above,
                        source_ir,
                        value,
                        format_i128(unsigned_max(target) as i128, source)
                    ));
                    let ov = self.fresh_temp();
                    self.emit_instr(format!("{} = or i1 {}, {}", ov, neg, above));
                    out_of_range = Some(ov);
                }
            }
        } else {
            // unsigned source
            if target.is_signed_integer() || tgt_bits < src_bits {
                let max = if target.is_signed_integer() {
                    signed_max(target) as u128
                } else {
                    unsigned_max(target)
                };
                let above = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = icmp ugt {} {}, {}",
                    above,
                    source_ir,
                    value,
                    format_u128(max, source)
                ));
                out_of_range = Some(above);
            }
        }
        if let Some(ov) = out_of_range {
            self.emit_overflow_trap(ov, "INTEGER_OVERFLOW")?;
        }

        let result = if src_bits == tgt_bits {
            value
        } else if src_bits < tgt_bits {
            let op = if source.is_signed_integer() {
                "sext"
            } else {
                "zext"
            };
            let t = self.fresh_temp();
            self.emit_instr(format!(
                "{} = {} {} {} to {}",
                t, op, source_ir, value, target_ir
            ));
            t
        } else {
            let t = self.fresh_temp();
            self.emit_instr(format!(
                "{} = trunc {} {} to {}",
                t, source_ir, value, target_ir
            ));
            t
        };
        Ok((result, target))
    }

    fn emit_float_to_int_cast(
        &mut self,
        value: String,
        source: Type,
        target: Type,
    ) -> Result<(String, Type), String> {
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
        self.emit_instr(format!(
            "{} = call double @llvm.fabs.f64(double {})",
            abs, v
        ));
        let max_f64 = "0x7FEFFFFFFFFFFFFF"; // f64::MAX
        let finite = self.fresh_temp();
        self.emit_instr(format!("{} = fcmp ole double {}, {}", finite, abs, max_f64));
        self.emit_trap_if_not(finite, "INTEGER_OVERFLOW")?;

        // bounds check
        let lower_bound = if target.is_signed_integer() {
            -(2f64.powi((int_bits(target) - 1) as i32))
        } else {
            0.0
        };
        let upper_bound =
            2f64.powi((int_bits(target) - if target.is_signed_integer() { 1 } else { 0 }) as i32);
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
        let op = if target.is_signed_integer() {
            "fptosi"
        } else {
            "fptoui"
        };
        let conv = self.fresh_temp();
        self.emit_instr(format!("{} = {} double {} to {}", conv, op, v, tgt_ir));

        // round-trip check for integrality
        let back_op = if target.is_signed_integer() {
            "sitofp"
        } else {
            "uitofp"
        };
        let back = self.fresh_temp();
        self.emit_instr(format!(
            "{} = {} {} {} to double",
            back, back_op, tgt_ir, conv
        ));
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
        if self.is_terminated() {
            return Ok(());
        }
        let trap_block = self.fresh_block("trap");
        let cont_block = self.fresh_block("cont");
        self.emit_terminator(format!(
            "br i1 {}, label %{}, label %{}",
            cond, trap_block, cont_block
        ));
        self.set_block(trap_block.clone());
        self.emit_trap_body(kind)?;
        self.set_block(cont_block);
        Ok(())
    }

    fn emit_trap_if_not(&mut self, cond: String, kind: &str) -> Result<(), String> {
        if self.is_terminated() {
            return Ok(());
        }
        let trap_block = self.fresh_block("trap");
        let cont_block = self.fresh_block("cont");
        self.emit_terminator(format!(
            "br i1 {}, label %{}, label %{}",
            cond, cont_block, trap_block
        ));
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
        let fabs_intrinsic = if ty == Type::F32 {
            "llvm.fabs.f32"
        } else {
            "llvm.fabs.f64"
        };
        self.emit_instr(format!(
            "{} = call {} @{}({} {})",
            abs, ty_ir, fabs_intrinsic, ty_ir, val
        ));
        let max_const = if ty == Type::F32 {
            "0x47EFFFFFE0000000"
        } else {
            "0x7FEFFFFFFFFFFFFF"
        };
        let finite = self.fresh_temp();
        self.emit_instr(format!(
            "{} = fcmp ole {} {}, {}",
            finite, ty_ir, abs, max_const
        ));
        self.emit_trap_if_not(finite, "INTEGER_OVERFLOW")?;
        Ok(())
    }
}

impl<'a> Codegen<'a> {
    fn intern_string(&mut self, value: &str) -> String {
        if let Some(existing) = self.string_globals.get(value) {
            return existing.clone();
        }
        let id = *self.string_counter;
        *self.string_counter += 1;
        let sym = format!("@.str.{id}");
        let bytes = value.as_bytes();
        let total_len = bytes.len() + 1;
        let mut escaped = String::with_capacity(bytes.len() * 4);
        for &b in bytes {
            match b {
                b' ' => escaped.push(' '),
                b'"' => escaped.push_str("\\22"),
                b'\\' => escaped.push_str("\\5C"),
                b if b.is_ascii_graphic() => escaped.push(b as char),
                b => {
                    write!(escaped, "\\{:02X}", b).unwrap();
                }
            }
        }
        escaped.push_str("\\00");
        self.globals.push(format!(
            "{sym} = private unnamed_addr constant [{total_len} x i8] c\"{escaped}\", align 1"
        ));
        self.string_globals.insert(value.to_string(), sym.clone());
        sym
    }

    fn emit_to_f64(&mut self, val: String, ty: Type) -> Result<String, String> {
        if ty == Type::F64 {
            return Ok(val);
        }
        if ty == Type::F32 {
            let t = self.fresh_temp();
            self.emit_instr(format!("{} = fpext float {} to double", t, val));
            return Ok(t);
        }
        if ty.is_integer() {
            let ty_ir = llvm_type(ty).unwrap();
            let op = if ty.is_signed_integer() {
                "sitofp"
            } else {
                "uitofp"
            };
            let t = self.fresh_temp();
            self.emit_instr(format!("{} = {} {} {} to double", t, op, ty_ir, val));
            return Ok(t);
        }
        Err(unsupported(
            self.function,
            format!("cannot coerce {} to f64", ty.display()),
        ))
    }

    fn emit_to_i32(&mut self, val: String, ty: Type) -> Result<String, String> {
        if ty == Type::I32 || ty == Type::U32 {
            return Ok(val);
        }
        if ty.is_integer() {
            let ty_ir = llvm_type(ty).unwrap();
            let op = if int_bits(ty) > 32 {
                "trunc"
            } else if ty.is_signed_integer() {
                "sext"
            } else {
                "zext"
            };
            let t = self.fresh_temp();
            self.emit_instr(format!("{} = {} {} {} to i32", t, op, ty_ir, val));
            return Ok(t);
        }
        if matches!(ty, Type::F32 | Type::F64) {
            let d = self.emit_to_f64(val, ty)?;
            let t = self.fresh_temp();
            self.emit_instr(format!("{} = fptosi double {} to i32", t, d));
            return Ok(t);
        }
        Err(unsupported(
            self.function,
            format!("cannot coerce {} to i32", ty.display()),
        ))
    }

    fn emit_to_i64(&mut self, val: String, ty: Type) -> Result<String, String> {
        if ty == Type::I64 || ty == Type::U64 {
            return Ok(val);
        }
        if ty.is_integer() {
            let ty_ir = llvm_type(ty).unwrap();
            let op = if int_bits(ty) > 64 {
                "trunc"
            } else if ty.is_signed_integer() {
                "sext"
            } else {
                "zext"
            };
            let t = self.fresh_temp();
            self.emit_instr(format!("{} = {} {} {} to i64", t, op, ty_ir, val));
            return Ok(t);
        }
        if matches!(ty, Type::F32 | Type::F64) {
            let d = self.emit_to_f64(val, ty)?;
            let t = self.fresh_temp();
            self.emit_instr(format!("{} = fptosi double {} to i64", t, d));
            return Ok(t);
        }
        Err(unsupported(
            self.function,
            format!("cannot coerce {} to i64", ty.display()),
        ))
    }

    fn emit_str_arith(
        &mut self,
        left: String,
        operator: BinaryOperator,
        right: String,
    ) -> Result<(String, Type), String> {
        if operator != BinaryOperator::Add {
            return Err(unsupported(
                self.function,
                "only '+' is supported on strings".to_string(),
            ));
        }
        self.externs
            .insert("declare i64 @strlen(ptr noundef)".to_string());
        self.externs
            .insert("declare ptr @malloc(i64 noundef)".to_string());
        self.externs
            .insert("declare ptr @strcpy(ptr noundef, ptr noundef)".to_string());
        self.externs
            .insert("declare ptr @strcat(ptr noundef, ptr noundef)".to_string());
        let len_l = self.fresh_temp();
        let len_r = self.fresh_temp();
        self.emit_instr(format!("{} = call i64 @strlen(ptr {})", len_l, left));
        self.emit_instr(format!("{} = call i64 @strlen(ptr {})", len_r, right));
        let total = self.fresh_temp();
        self.emit_instr(format!("{} = add i64 {}, {}", total, len_l, len_r));
        let total1 = self.fresh_temp();
        self.emit_instr(format!("{} = add i64 {}, 1", total1, total));
        let buf = self.fresh_temp();
        self.emit_instr(format!("{} = call ptr @malloc(i64 {})", buf, total1));
        self.emit_instr(format!("call ptr @strcpy(ptr {}, ptr {})", buf, left));
        self.emit_instr(format!("call ptr @strcat(ptr {}, ptr {})", buf, right));
        Ok((buf, Type::Str))
    }

    #[allow(clippy::too_many_lines)]
    fn emit_builtin_call(
        &mut self,
        name: &str,
        arguments: &[Expression],
        expected: Option<Type>,
    ) -> Result<Option<Option<(String, Type)>>, String> {
        let handled: (String, Type) = match name {
            "print" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "print requires at least 1 argument".to_string(),
                    ));
                }
                let (val, ty) = self.emit_expression(&arguments[0], None)?;
                match ty {
                    Type::Str => {
                        self.externs
                            .insert("declare i32 @puts(ptr noundef)".to_string());
                        self.emit_instr(format!("call i32 @puts(ptr {})", val));
                    }
                    Type::I32 | Type::U32 => {
                        let fmt = self.intern_string("%d\n");
                        self.externs
                            .insert("declare i32 @printf(ptr noundef, ...)".to_string());
                        self.emit_instr(format!(
                            "call i32 (ptr, ...) @printf(ptr {}, i32 {})",
                            fmt, val
                        ));
                    }
                    Type::I64 | Type::U64 => {
                        let fmt = self.intern_string("%lld\n");
                        self.externs
                            .insert("declare i32 @printf(ptr noundef, ...)".to_string());
                        self.emit_instr(format!(
                            "call i32 (ptr, ...) @printf(ptr {}, i64 {})",
                            fmt, val
                        ));
                    }
                    Type::F64 => {
                        let fmt = self.intern_string("%g\n");
                        self.externs
                            .insert("declare i32 @printf(ptr noundef, ...)".to_string());
                        self.emit_instr(format!(
                            "call i32 (ptr, ...) @printf(ptr {}, double {})",
                            fmt, val
                        ));
                    }
                    Type::F32 => {
                        let d = self.emit_to_f64(val, ty)?;
                        let fmt = self.intern_string("%g\n");
                        self.externs
                            .insert("declare i32 @printf(ptr noundef, ...)".to_string());
                        self.emit_instr(format!(
                            "call i32 (ptr, ...) @printf(ptr {}, double {})",
                            fmt, d
                        ));
                    }
                    Type::Bool => {
                        let fmt_t = self.intern_string("true\n");
                        let fmt_f = self.intern_string("false\n");
                        let sel = self.fresh_temp();
                        self.emit_instr(format!(
                            "{} = select i1 {}, ptr {}, ptr {}",
                            sel, val, fmt_t, fmt_f
                        ));
                        self.externs
                            .insert("declare i32 @puts(ptr noundef)".to_string());
                        self.emit_instr(format!("call i32 @puts(ptr {})", sel));
                    }
                    _ => {
                        let s = self.intern_string("<value>");
                        self.externs
                            .insert("declare i32 @puts(ptr noundef)".to_string());
                        self.emit_instr(format!("call i32 @puts(ptr {})", s));
                    }
                }
                return Ok(Some(None));
            }
            "to_str" | "str" => {
                if arguments.is_empty() {
                    let sym = self.intern_string("");
                    (sym, Type::Str)
                } else {
                    let (val, ty) = self.emit_expression(&arguments[0], None)?;
                    match ty {
                        Type::Str => (val, Type::Str),
                        Type::I32 | Type::U32 => {
                            self.externs
                                .insert("declare i32 @snprintf(ptr, i64, ptr, ...)".to_string());
                            self.externs
                                .insert("declare ptr @malloc(i64 noundef)".to_string());
                            let buf = self.fresh_temp();
                            self.emit_instr(format!("{} = call ptr @malloc(i64 32)", buf));
                            let fmt = self.intern_string("%d");
                            self.emit_instr(format!("call i32 (ptr, i64, ptr, ...) @snprintf(ptr {}, i64 32, ptr {}, i32 {})", buf, fmt, val));
                            (buf, Type::Str)
                        }
                        Type::I64 | Type::U64 => {
                            self.externs
                                .insert("declare i32 @snprintf(ptr, i64, ptr, ...)".to_string());
                            self.externs
                                .insert("declare ptr @malloc(i64 noundef)".to_string());
                            let buf = self.fresh_temp();
                            self.emit_instr(format!("{} = call ptr @malloc(i64 32)", buf));
                            let fmt = self.intern_string("%lld");
                            self.emit_instr(format!("call i32 (ptr, i64, ptr, ...) @snprintf(ptr {}, i64 32, ptr {}, i64 {})", buf, fmt, val));
                            (buf, Type::Str)
                        }
                        Type::F64 => {
                            self.externs
                                .insert("declare i32 @snprintf(ptr, i64, ptr, ...)".to_string());
                            self.externs
                                .insert("declare ptr @malloc(i64 noundef)".to_string());
                            let buf = self.fresh_temp();
                            self.emit_instr(format!("{} = call ptr @malloc(i64 32)", buf));
                            let fmt = self.intern_string("%g");
                            self.emit_instr(format!("call i32 (ptr, i64, ptr, ...) @snprintf(ptr {}, i64 32, ptr {}, double {})", buf, fmt, val));
                            (buf, Type::Str)
                        }
                        Type::Bool => {
                            let st = self.intern_string("true");
                            let sf = self.intern_string("false");
                            let sel = self.fresh_temp();
                            self.emit_instr(format!(
                                "{} = select i1 {}, ptr {}, ptr {}",
                                sel, val, st, sf
                            ));
                            (sel, Type::Str)
                        }
                        _ => {
                            let s = self.intern_string("<value>");
                            (s, Type::Str)
                        }
                    }
                }
            }
            "str_len" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "str_len requires 1 arg".to_string(),
                    ));
                }
                let (val, _ty) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                self.externs
                    .insert("declare i64 @strlen(ptr noundef)".to_string());
                let len64 = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", len64, val));
                let len32 = self.fresh_temp();
                self.emit_instr(format!("{} = trunc i64 {} to i32", len32, len64));
                (len32, Type::I32)
            }
            "str_contains" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "str_contains requires 2 args".to_string(),
                    ));
                }
                self.externs
                    .insert("declare ptr @strstr(ptr noundef, ptr noundef)".to_string());
                let (haystack, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                let (needle, _) = self.emit_expression(&arguments[1], Some(Type::Str))?;
                let res = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call ptr @strstr(ptr {}, ptr {})",
                    res, haystack, needle
                ));
                let cmp = self.fresh_temp();
                self.emit_instr(format!("{} = icmp ne ptr {}, null", cmp, res));
                (cmp, Type::Bool)
            }
            "str_starts_with" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "str_starts_with requires 2 args".to_string(),
                    ));
                }
                self.externs
                    .insert("declare i32 @strncmp(ptr, ptr, i64)".to_string());
                self.externs
                    .insert("declare i64 @strlen(ptr noundef)".to_string());
                let (haystack, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                let (needle, _) = self.emit_expression(&arguments[1], Some(Type::Str))?;
                let nlen = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", nlen, needle));
                let cmp = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call i32 @strncmp(ptr {}, ptr {}, i64 {})",
                    cmp, haystack, needle, nlen
                ));
                let eq = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq i32 {}, 0", eq, cmp));
                (eq, Type::Bool)
            }
            "str_ends_with" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "str_ends_with requires 2 args".to_string(),
                    ));
                }
                self.externs
                    .insert("declare i64 @strlen(ptr noundef)".to_string());
                self.externs
                    .insert("declare i32 @strcmp(ptr noundef, ptr noundef)".to_string());
                let (haystack, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                let (needle, _) = self.emit_expression(&arguments[1], Some(Type::Str))?;
                let hlen = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", hlen, haystack));
                let nlen = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", nlen, needle));
                let ge = self.fresh_temp();
                self.emit_instr(format!("{} = icmp sge i64 {}, {}", ge, hlen, nlen));
                let check_block = self.fresh_block("ends_with.check");
                let false_block = self.fresh_block("ends_with.false");
                let merge_block = self.fresh_block("ends_with.merge");
                let result_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca i1, align 1", result_ptr));
                self.emit_instr(format!("store i1 false, ptr {}, align 1", result_ptr));
                self.emit_terminator(format!(
                    "br i1 {}, label %{}, label %{}",
                    ge, check_block, false_block
                ));
                self.set_block(check_block);
                let diff = self.fresh_temp();
                self.emit_instr(format!("{} = sub i64 {}, {}", diff, hlen, nlen));
                let tail_ptr = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 {}",
                    tail_ptr, haystack, diff
                ));
                let cmp_res = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call i32 @strcmp(ptr {}, ptr {})",
                    cmp_res, tail_ptr, needle
                ));
                let eq = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq i32 {}, 0", eq, cmp_res));
                self.emit_instr(format!("store i1 {}, ptr {}, align 1", eq, result_ptr));
                self.emit_terminator(format!("br label %{}", merge_block));
                self.set_block(false_block);
                self.emit_terminator(format!("br label %{}", merge_block));
                self.set_block(merge_block);
                let out = self.fresh_temp();
                self.emit_instr(format!("{} = load i1, ptr {}, align 1", out, result_ptr));
                (out, Type::Bool)
            }
            "str_replace" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "str_replace requires at least 1 arg".to_string(),
                    ));
                }
                let (src, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                (src, Type::Str)
            }
            "str_trim" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "str_trim requires 1 arg".to_string(),
                    ));
                }
                let (src, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                (src, Type::Str)
            }
            "str_to_upper" | "str_upper" | "str_to_lower" | "str_lower" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "str_upper/lower requires 1 arg".to_string(),
                    ));
                }
                let (src, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                (src, Type::Str)
            }
            "str_substring" | "str_slice" => {
                if arguments.len() < 3 {
                    return Err(unsupported(
                        self.function,
                        "str_substring requires 3 args (str, start, len)".to_string(),
                    ));
                }
                self.externs.insert("declare ptr @malloc(i64)".to_string());
                self.externs
                    .insert("declare ptr @memcpy(ptr, ptr, i64)".to_string());
                let (src, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                let (start_v, start_ty) = self.emit_expression(&arguments[1], None)?;
                let (len_v, len_ty) = self.emit_expression(&arguments[2], None)?;
                let start32 = self.emit_to_i32(start_v, start_ty)?;
                let len32 = self.emit_to_i32(len_v, len_ty)?;
                let start64 = self.fresh_temp();
                self.emit_instr(format!("{} = sext i32 {} to i64", start64, start32));
                let len64 = self.fresh_temp();
                self.emit_instr(format!("{} = sext i32 {} to i64", len64, len32));
                let buf_sz = self.fresh_temp();
                self.emit_instr(format!("{} = add i64 {}, 1", buf_sz, len64));
                let buf = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 {})", buf, buf_sz));
                let src_ptr = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 {}",
                    src_ptr, src, start64
                ));
                self.emit_instr(format!(
                    "call ptr @memcpy(ptr {}, ptr {}, i64 {})",
                    buf, src_ptr, len64
                ));
                let null_slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 {}",
                    null_slot, buf, len64
                ));
                self.emit_instr(format!("store i8 0, ptr {}, align 1", null_slot));
                (buf, Type::Str)
            }
            "str_concat" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "str_concat requires 2 args".to_string(),
                    ));
                }
                self.externs
                    .insert("declare i64 @strlen(ptr noundef)".to_string());
                self.externs.insert("declare ptr @malloc(i64)".to_string());
                self.externs
                    .insert("declare ptr @memcpy(ptr, ptr, i64)".to_string());
                let (a, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                let (b, _) = self.emit_expression(&arguments[1], Some(Type::Str))?;
                let alen = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", alen, a));
                let blen = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", blen, b));
                let total = self.fresh_temp();
                self.emit_instr(format!("{} = add i64 {}, {}", total, alen, blen));
                let total1 = self.fresh_temp();
                self.emit_instr(format!("{} = add i64 {}, 1", total1, total));
                let buf = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 {})", buf, total1));
                self.emit_instr(format!(
                    "call ptr @memcpy(ptr {}, ptr {}, i64 {})",
                    buf, a, alen
                ));
                let bstart = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 {}",
                    bstart, buf, alen
                ));
                self.emit_instr(format!(
                    "call ptr @memcpy(ptr {}, ptr {}, i64 {})",
                    bstart, b, blen
                ));
                let null_slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 {}",
                    null_slot, buf, total
                ));
                self.emit_instr(format!("store i8 0, ptr {}, align 1", null_slot));
                (buf, Type::Str)
            }
            "map_len" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "map_len requires 1 arg".to_string(),
                    ));
                }
                let (hdr, _ty) = self.emit_expression(&arguments[0], None)?;
                let len64 = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", len64, hdr));
                let len32 = self.fresh_temp();
                self.emit_instr(format!("{} = trunc i64 {} to i32", len32, len64));
                (len32, Type::I32)
            }
            "platform_name" => {
                let triple = self.target_triple.clone();
                let sym = self.intern_string(&triple);
                (sym, Type::Str)
            }
            "math_abs" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "math_abs requires 1 arg".to_string(),
                    ));
                }
                let (val, ty) = self.emit_expression(&arguments[0], expected)?;
                if ty == Type::F64 {
                    self.externs
                        .insert("declare double @llvm.fabs.f64(double)".to_string());
                    let t = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = call double @llvm.fabs.f64(double {})",
                        t, val
                    ));
                    (t, Type::F64)
                } else if ty == Type::F32 {
                    self.externs
                        .insert("declare float @llvm.fabs.f32(float)".to_string());
                    let t = self.fresh_temp();
                    self.emit_instr(format!("{} = call float @llvm.fabs.f32(float {})", t, val));
                    (t, Type::F32)
                } else if ty.is_signed_integer() {
                    let ty_ir = llvm_type(ty).unwrap();
                    let neg = self.fresh_temp();
                    self.emit_instr(format!("{} = sub {} 0, {}", neg, ty_ir, val));
                    let is_neg = self.fresh_temp();
                    self.emit_instr(format!("{} = icmp slt {} {}, 0", is_neg, ty_ir, val));
                    let t = self.fresh_temp();
                    self.emit_instr(format!(
                        "{} = select i1 {}, {} {}, {} {}",
                        t, is_neg, ty_ir, neg, ty_ir, val
                    ));
                    (t, ty)
                } else {
                    (val, ty)
                }
            }
            "math_sqrt" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "math_sqrt requires 1 arg".to_string(),
                    ));
                }
                let (val, ty) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let d = self.emit_to_f64(val, ty)?;
                self.externs
                    .insert("declare double @llvm.sqrt.f64(double)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = call double @llvm.sqrt.f64(double {})", t, d));
                (t, Type::F64)
            }
            "math_sin" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "math_sin requires 1 arg".to_string(),
                    ));
                }
                let (val, ty) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let d = self.emit_to_f64(val, ty)?;
                self.externs
                    .insert("declare double @llvm.sin.f64(double)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = call double @llvm.sin.f64(double {})", t, d));
                (t, Type::F64)
            }
            "math_cos" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "math_cos requires 1 arg".to_string(),
                    ));
                }
                let (val, ty) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let d = self.emit_to_f64(val, ty)?;
                self.externs
                    .insert("declare double @llvm.cos.f64(double)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = call double @llvm.cos.f64(double {})", t, d));
                (t, Type::F64)
            }
            "math_exp" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "math_exp requires 1 arg".to_string(),
                    ));
                }
                let (val, ty) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let d = self.emit_to_f64(val, ty)?;
                self.externs
                    .insert("declare double @llvm.exp.f64(double)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = call double @llvm.exp.f64(double {})", t, d));
                (t, Type::F64)
            }
            "math_log" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "math_log requires 1 arg".to_string(),
                    ));
                }
                let (val, ty) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let d = self.emit_to_f64(val, ty)?;
                self.externs
                    .insert("declare double @llvm.log.f64(double)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = call double @llvm.log.f64(double {})", t, d));
                (t, Type::F64)
            }
            "math_floor" | "math_ceil" | "math_round" | "math_tan" | "math_log10" => {
                let intrinsic = match name {
                    "math_floor" => "llvm.floor.f64",
                    "math_ceil" => "llvm.ceil.f64",
                    "math_round" => "llvm.round.f64",
                    "math_tan" => "llvm.tan.f64",
                    _ => "llvm.log10.f64",
                };
                if arguments.len() != 1 {
                    return Err(unsupported(self.function, format!("{name} requires 1 arg")));
                }
                let (val, ty) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let value = self.emit_to_f64(val, ty)?;
                self.externs
                    .insert(format!("declare double @{intrinsic}(double)"));
                let t = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call double @{intrinsic}(double {})",
                    t, value
                ));
                (t, Type::F64)
            }
            "math_atan2" => {
                if arguments.len() != 2 {
                    return Err(unsupported(
                        self.function,
                        "math_atan2 requires 2 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::F64))?;
                let da = self.emit_to_f64(a, ta)?;
                let db = self.emit_to_f64(b, tb)?;
                self.externs
                    .insert("declare double @llvm.atan2.f64(double, double)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call double @llvm.atan2.f64(double {}, double {})",
                    t, da, db
                ));
                (t, Type::F64)
            }
            "math_lerp" => {
                if arguments.len() != 3 {
                    return Err(unsupported(
                        self.function,
                        "math_lerp requires 3 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::F64))?;
                let (t_value, tt) = self.emit_expression(&arguments[2], Some(Type::F64))?;
                let da = self.emit_to_f64(a, ta)?;
                let db = self.emit_to_f64(b, tb)?;
                let dt = self.emit_to_f64(t_value, tt)?;
                let delta = self.fresh_temp();
                self.emit_instr(format!("{} = fsub double {}, {}", delta, db, da));
                let scaled = self.fresh_temp();
                self.emit_instr(format!("{} = fmul double {}, {}", scaled, delta, dt));
                let result = self.fresh_temp();
                self.emit_instr(format!("{} = fadd double {}, {}", result, da, scaled));
                (result, Type::F64)
            }
            "math_pow" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "math_pow requires 2 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::F64))?;
                let da = self.emit_to_f64(a, ta)?;
                let db = self.emit_to_f64(b, tb)?;
                self.externs
                    .insert("declare double @llvm.pow.f64(double, double)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call double @llvm.pow.f64(double {}, double {})",
                    t, da, db
                ));
                (t, Type::F64)
            }
            "math_min" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "math_min requires 2 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::F64))?;
                let da = self.emit_to_f64(a, ta)?;
                let db = self.emit_to_f64(b, tb)?;
                self.externs
                    .insert("declare double @llvm.minnum.f64(double, double)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call double @llvm.minnum.f64(double {}, double {})",
                    t, da, db
                ));
                (t, Type::F64)
            }
            "math_max" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "math_max requires 2 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::F64))?;
                let da = self.emit_to_f64(a, ta)?;
                let db = self.emit_to_f64(b, tb)?;
                self.externs
                    .insert("declare double @llvm.maxnum.f64(double, double)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call double @llvm.maxnum.f64(double {}, double {})",
                    t, da, db
                ));
                (t, Type::F64)
            }
            "math_clamp" => {
                if arguments.len() < 3 {
                    return Err(unsupported(
                        self.function,
                        "math_clamp requires 3 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::F64))?;
                let (c, tc) = self.emit_expression(&arguments[2], Some(Type::F64))?;
                let da = self.emit_to_f64(a, ta)?;
                let db = self.emit_to_f64(b, tb)?;
                let dc = self.emit_to_f64(c, tc)?;
                self.externs
                    .insert("declare double @llvm.maxnum.f64(double, double)".to_string());
                self.externs
                    .insert("declare double @llvm.minnum.f64(double, double)".to_string());
                let lo = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call double @llvm.maxnum.f64(double {}, double {})",
                    lo, da, db
                ));
                let hi = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call double @llvm.minnum.f64(double {}, double {})",
                    hi, lo, dc
                ));
                (hi, Type::F64)
            }
            "phys_ohms_law" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "phys_ohms_law requires 2 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::F64))?;
                let da = self.emit_to_f64(a, ta)?;
                let db = self.emit_to_f64(b, tb)?;
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = fmul double {}, {}", t, da, db));
                (t, Type::F64)
            }
            "phys_kinetic_energy" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "phys_kinetic_energy requires 2 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::F64))?;
                let m = self.emit_to_f64(a, ta)?;
                let v = self.emit_to_f64(b, tb)?;
                let half = format_float_f64(0.5);
                let t1 = self.fresh_temp();
                self.emit_instr(format!("{} = fmul double {}, {}", t1, half, m));
                let t2 = self.fresh_temp();
                self.emit_instr(format!("{} = fmul double {}, {}", t2, t1, v));
                let t3 = self.fresh_temp();
                self.emit_instr(format!("{} = fmul double {}, {}", t3, t2, v));
                (t3, Type::F64)
            }
            "agi_screen_shape_for" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "agi_screen_shape_for requires 1 arg".to_string(),
                    ));
                }
                let (val, ty) = self.emit_expression(&arguments[0], Some(Type::I32))?;
                let w = self.emit_to_i32(val, ty)?;
                let is_desktop = self.fresh_temp();
                self.emit_instr(format!("{} = icmp sge i32 {}, 1024", is_desktop, w));
                let desktop = self.intern_string("desktop");
                let mobile = self.intern_string("mobile");
                let sel = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = select i1 {}, ptr {}, ptr {}",
                    sel, is_desktop, desktop, mobile
                ));
                (sel, Type::Str)
            }
            "agi_density_scale" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "agi_density_scale requires 1 arg".to_string(),
                    ));
                }
                let (val, _ty) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                let touch_sym = self.intern_string("touch");
                self.externs
                    .insert("declare i32 @strcmp(ptr noundef, ptr noundef)".to_string());
                let cmp = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call i32 @strcmp(ptr {}, ptr {})",
                    cmp, val, touch_sym
                ));
                let is_touch = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq i32 {}, 0", is_touch, cmp));
                let hi = format_float_f64(1.25);
                let lo = format_float_f64(1.0);
                let res = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = select i1 {}, double {}, double {}",
                    res, is_touch, hi, lo
                ));
                (res, Type::F64)
            }
            "agi_adaptive_font" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "agi_adaptive_font requires 2 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::I32))?;
                let base = self.emit_to_f64(a, ta)?;
                let w = self.emit_to_i32(b, tb)?;
                let is_tablet = self.fresh_temp();
                self.emit_instr(format!("{} = icmp sge i32 {}, 768", is_tablet, w));
                let scale = format_float_f64(1.15);
                let one = format_float_f64(1.0);
                let factor = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = select i1 {}, double {}, double {}",
                    factor, is_tablet, scale, one
                ));
                let res = self.fresh_temp();
                self.emit_instr(format!("{} = fmul double {}, {}", res, base, factor));
                (res, Type::F64)
            }
            "agi_contrast_guard" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "agi_contrast_guard requires 2 args".to_string(),
                    ));
                }
                let (fg, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                let (bg, _) = self.emit_expression(&arguments[1], Some(Type::Str))?;
                self.externs
                    .insert("declare i32 @strcmp(ptr noundef, ptr noundef)".to_string());
                let cmp = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call i32 @strcmp(ptr {}, ptr {})",
                    cmp, fg, bg
                ));
                let same = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq i32 {}, 0", same, cmp));
                let fallback = self.intern_string("#f8fafc");
                let sel = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = select i1 {}, ptr {}, ptr {}",
                    sel, same, fallback, fg
                ));
                (sel, Type::Str)
            }
            "agi_fold_hinge" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "agi_fold_hinge requires 1 arg".to_string(),
                    ));
                }
                let (val, ty) = self.emit_expression(&arguments[0], Some(Type::F64))?;
                let a = self.emit_to_f64(val, ty)?;
                let folded = self.intern_string("folded");
                let tabletop = self.intern_string("tabletop");
                let flat = self.intern_string("flat");
                let lt30 = self.fresh_temp();
                self.emit_instr(format!("{} = fcmp olt double {}, 3.000000e+01", lt30, a));
                let lt150 = self.fresh_temp();
                self.emit_instr(format!("{} = fcmp olt double {}, 1.500000e+02", lt150, a));
                let mid = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = select i1 {}, ptr {}, ptr {}",
                    mid, lt150, tabletop, flat
                ));
                let res = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = select i1 {}, ptr {}, ptr {}",
                    res, lt30, folded, mid
                ));
                (res, Type::Str)
            }
            "agi_widget_predict" => {
                let sym = self.intern_string("button");
                (sym, Type::Str)
            }
            "agi_battery_adapt" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "agi_battery_adapt requires 2 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::I32))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::I32))?;
                let pct = self.emit_to_i32(a, ta)?;
                let hz = self.emit_to_i32(b, tb)?;
                let low = self.fresh_temp();
                self.emit_instr(format!("{} = icmp slt i32 {}, 20", low, pct));
                let res = self.fresh_temp();
                self.emit_instr(format!("{} = select i1 {}, i32 60, i32 {}", res, low, hz));
                (res, Type::I32)
            }
            "agi_bandwidth_adapt" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "agi_bandwidth_adapt requires 1 arg".to_string(),
                    ));
                }
                let (val, ty) = self.emit_expression(&arguments[0], Some(Type::I32))?;
                let k = self.emit_to_i32(val, ty)?;
                let is_low = self.fresh_temp();
                self.emit_instr(format!("{} = icmp slt i32 {}, 1000", is_low, k));
                let slow = self.intern_string("low");
                let fast = self.intern_string("high");
                let res = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = select i1 {}, ptr {}, ptr {}",
                    res, is_low, slow, fast
                ));
                (res, Type::Str)
            }
            "agi_rtl_mirror" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "agi_rtl_mirror requires 1 arg".to_string(),
                    ));
                }
                let (val, _ty) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                self.externs
                    .insert("declare i32 @strcmp(ptr noundef, ptr noundef)".to_string());
                let ar = self.intern_string("ar");
                let he = self.intern_string("he");
                let c1 = self.fresh_temp();
                let c2 = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = call i32 @strcmp(ptr {}, ptr {})",
                    c1, val, ar
                ));
                self.emit_instr(format!(
                    "{} = call i32 @strcmp(ptr {}, ptr {})",
                    c2, val, he
                ));
                let b1 = self.fresh_temp();
                let b2 = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq i32 {}, 0", b1, c1));
                self.emit_instr(format!("{} = icmp eq i32 {}, 0", b2, c2));
                let res = self.fresh_temp();
                self.emit_instr(format!("{} = or i1 {}, {}", res, b1, b2));
                (res, Type::Bool)
            }
            "agi_auto_reflow" => {
                if arguments.len() < 2 {
                    return Err(unsupported(
                        self.function,
                        "agi_auto_reflow requires 2 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::I32))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::I32))?;
                let w = self.emit_to_i32(a, ta)?;
                let mw = self.emit_to_i32(b, tb)?;
                let wf = self.fresh_temp();
                let mwf = self.fresh_temp();
                self.emit_instr(format!("{} = sitofp i32 {} to double", wf, w));
                self.emit_instr(format!("{} = sitofp i32 {} to double", mwf, mw));
                let div = self.fresh_temp();
                self.emit_instr(format!("{} = fdiv double {}, {}", div, wf, mwf));
                let col_f = self.fresh_temp();
                self.emit_instr(format!("{} = fptosi double {} to i32", col_f, div));
                let one = self.fresh_temp();
                self.emit_instr(format!("{} = icmp slt i32 {}, 1", one, col_f));
                let res = self.fresh_temp();
                self.emit_instr(format!("{} = select i1 {}, i32 1, i32 {}", res, one, col_f));
                (res, Type::I32)
            }
            "agi_voice_bind" => ("1".to_string(), Type::Bool),
            "agi_focus_orchestrate" => {
                if arguments.len() < 3 {
                    return Err(unsupported(
                        self.function,
                        "agi_focus_orchestrate requires 3 args".to_string(),
                    ));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::I32))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::I32))?;
                let (c, tc) = self.emit_expression(&arguments[2], Some(Type::I32))?;
                let cur = self.emit_to_i32(a, ta)?;
                let del = self.emit_to_i32(b, tb)?;
                let cnt = self.emit_to_i32(c, tc)?;
                let sum = self.fresh_temp();
                self.emit_instr(format!("{} = add i32 {}, {}", sum, cur, del));
                let res = self.fresh_temp();
                self.emit_instr(format!("{} = srem i32 {}, {}", res, sum, cnt));
                (res, Type::I32)
            }
            "agi_ui_morph" => {
                let sym = self.intern_string("<ui_morph />");
                (sym, Type::Str)
            }
            "agi_glance_mode" => {
                let sym = self.intern_string("<glance_mode />");
                (sym, Type::Str)
            }
            "agi_intent_layout" => {
                let sym = self.intern_string("<intent_layout />");
                (sym, Type::Str)
            }
            "agi_spatial_anchor" => {
                let sym = self.intern_string("<spatial_anchor />");
                (sym, Type::Str)
            }
            "list_len" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "list_len requires 1 arg".to_string(),
                    ));
                }
                let (hdr, ty) = self.emit_expression(&arguments[0], None)?;
                if !matches!(ty, Type::List(_)) {
                    return Err(unsupported(
                        self.function,
                        "list_len requires a list".to_string(),
                    ));
                }
                let len64 = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", len64, hdr));
                let len32 = self.fresh_temp();
                self.emit_instr(format!("{} = trunc i64 {} to i32", len32, len64));
                (len32, Type::I32)
            }
            "phys_const" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "phys_const requires 1 arg".to_string(),
                    ));
                }
                let key = match &arguments[0] {
                    Expression::String(s, _) => s.as_str(),
                    _ => {
                        return Err(unsupported(
                            self.function,
                            "phys_const requires a string literal key in native mode".to_string(),
                        ))
                    }
                };
                let val = match key {
                    "c" => 299_792_458.0,
                    "G" => 6.674_30e-11,
                    "h" => 6.626_070_15e-34,
                    "k_B" => 1.380_649e-23,
                    "N_A" => 6.022_140_76e23,
                    "e" => 1.602_176_634e-19,
                    _ => {
                        return Err(unsupported(
                            self.function,
                            format!("unknown physical constant '{key}'"),
                        ))
                    }
                };
                (format_float_f64(val), Type::F64)
            }
            "stat_mean" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        "stat_mean requires 1 arg".to_string(),
                    ));
                }
                let (hdr, ty) = self.emit_expression(&arguments[0], None)?;
                let Type::List(elem) = ty else {
                    return Err(unsupported(
                        self.function,
                        "stat_mean requires a list".to_string(),
                    ));
                };
                let elem_ty = elem.ty();
                let elem_ir = llvm_type(elem_ty).map_err(|_| {
                    unsupported(
                        self.function,
                        "unsupported stat_mean element type".to_string(),
                    )
                })?;
                let elem_align = align_of(elem_ty);
                let len64 = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", len64, hdr));
                let data_slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr i8, ptr {}, i64 16",
                    data_slot, hdr
                ));
                let data = self.fresh_temp();
                self.emit_instr(format!("{} = load ptr, ptr {}, align 8", data, data_slot));

                let sum_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca double, align 8", sum_ptr));
                self.emit_instr(format!(
                    "store double 0.000000e+00, ptr {}, align 8",
                    sum_ptr
                ));
                let idx_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca i64, align 8", idx_ptr));
                self.emit_instr(format!("store i64 0, ptr {}, align 8", idx_ptr));

                let cond_b = self.fresh_block("mean.cond");
                let body_b = self.fresh_block("mean.body");
                let done_b = self.fresh_block("mean.done");
                self.emit_terminator(format!("br label %{}", cond_b));

                self.set_block(cond_b.clone());
                let cur_i = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", cur_i, idx_ptr));
                let cmp = self.fresh_temp();
                self.emit_instr(format!("{} = icmp slt i64 {}, {}", cmp, cur_i, len64));
                self.emit_terminator(format!(
                    "br i1 {}, label %{}, label %{}",
                    cmp, body_b, done_b
                ));

                self.set_block(body_b);
                let slot = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = getelementptr {}, ptr {}, i64 {}",
                    slot, elem_ir, data, cur_i
                ));
                let raw_val = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = load {}, ptr {}, align {}",
                    raw_val, elem_ir, slot, elem_align
                ));
                let fval = self.emit_to_f64(raw_val, elem_ty)?;
                let cur_sum = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = load double, ptr {}, align 8",
                    cur_sum, sum_ptr
                ));
                let new_sum = self.fresh_temp();
                self.emit_instr(format!("{} = fadd double {}, {}", new_sum, cur_sum, fval));
                self.emit_instr(format!(
                    "store double {}, ptr {}, align 8",
                    new_sum, sum_ptr
                ));
                let next_i = self.fresh_temp();
                self.emit_instr(format!("{} = add nsw i64 {}, 1", next_i, cur_i));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", next_i, idx_ptr));
                self.emit_terminator(format!("br label %{}", cond_b));

                self.set_block(done_b);
                let total = self.fresh_temp();
                self.emit_instr(format!("{} = load double, ptr {}, align 8", total, sum_ptr));
                let is_zero = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq i64 {}, 0", is_zero, len64));
                let flen = self.fresh_temp();
                self.emit_instr(format!("{} = sitofp i64 {} to double", flen, len64));
                let quot = self.fresh_temp();
                self.emit_instr(format!("{} = fdiv double {}, {}", quot, total, flen));
                let mean = self.fresh_temp();
                self.emit_instr(format!(
                    "{} = select i1 {}, double 0.000000e+00, double {}",
                    mean, is_zero, quot
                ));
                (mean, Type::F64)
            }
            "stat_variance" | "stat_std_dev" => {
                if arguments.is_empty() {
                    return Err(unsupported(
                        self.function,
                        format!("{name} requires 1 arg"),
                    ));
                }
                let (hdr, ty) = self.emit_expression(&arguments[0], None)?;
                let Type::List(elem) = ty else {
                    return Err(unsupported(self.function, format!("{name} requires a list")));
                };
                let elem_ty = elem.ty();
                let elem_ir = llvm_type(elem_ty).map_err(|_| {
                    unsupported(self.function, format!("unsupported {name} element type"))
                })?;
                let elem_align = align_of(elem_ty);
                let len64 = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", len64, hdr));
                let data_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 16", data_slot, hdr));
                let data = self.fresh_temp();
                self.emit_instr(format!("{} = load ptr, ptr {}, align 8", data, data_slot));
                // compute mean first
                let sum_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca double, align 8", sum_ptr));
                self.emit_instr(format!("store double 0.000000e+00, ptr {}, align 8", sum_ptr));
                let idx_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca i64, align 8", idx_ptr));
                self.emit_instr(format!("store i64 0, ptr {}, align 8", idx_ptr));
                let mc = self.fresh_block("var.mean.cond");
                let mb = self.fresh_block("var.mean.body");
                let md = self.fresh_block("var.mean.done");
                self.emit_terminator(format!("br label %{}", mc));
                self.set_block(mc.clone());
                let mi = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", mi, idx_ptr));
                let mc2 = self.fresh_temp();
                self.emit_instr(format!("{} = icmp slt i64 {}, {}", mc2, mi, len64));
                self.emit_terminator(format!("br i1 {}, label %{}, label %{}", mc2, mb, md));
                self.set_block(mb.clone());
                let ms = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr {}, ptr {}, i64 {}", ms, elem_ir, data, mi));
                let mv = self.fresh_temp();
                self.emit_instr(format!("{} = load {}, ptr {}, align {}", mv, elem_ir, ms, elem_align));
                let mfv = self.emit_to_f64(mv, elem_ty)?;
                let cs = self.fresh_temp();
                self.emit_instr(format!("{} = load double, ptr {}, align 8", cs, sum_ptr));
                let ns = self.fresh_temp();
                self.emit_instr(format!("{} = fadd double {}, {}", ns, cs, mfv));
                self.emit_instr(format!("store double {}, ptr {}, align 8", ns, sum_ptr));
                let ni = self.fresh_temp();
                self.emit_instr(format!("{} = add nsw i64 {}, 1", ni, mi));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", ni, idx_ptr));
                self.emit_terminator(format!("br label %{}", mc));
                self.set_block(md.clone());
                let total_sum = self.fresh_temp();
                self.emit_instr(format!("{} = load double, ptr {}, align 8", total_sum, sum_ptr));
                let is_zero_len = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq i64 {}, 0", is_zero_len, len64));
                let flen = self.fresh_temp();
                self.emit_instr(format!("{} = sitofp i64 {} to double", flen, len64));
                let mean_val = self.fresh_temp();
                self.emit_instr(format!("{} = fdiv double {}, {}", mean_val, total_sum, flen));
                let mean_safe = self.fresh_temp();
                self.emit_instr(format!("{} = select i1 {}, double 0.000000e+00, double {}", mean_safe, is_zero_len, mean_val));
                // second pass: sum of squared differences
                let ss_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca double, align 8", ss_ptr));
                self.emit_instr(format!("store double 0.000000e+00, ptr {}, align 8", ss_ptr));
                self.emit_instr(format!("store i64 0, ptr {}, align 8", idx_ptr));
                let vc = self.fresh_block("var.cond");
                let vb = self.fresh_block("var.body");
                let vd = self.fresh_block("var.done");
                self.emit_terminator(format!("br label %{}", vc));
                self.set_block(vc.clone());
                let vi = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", vi, idx_ptr));
                let vc2 = self.fresh_temp();
                self.emit_instr(format!("{} = icmp slt i64 {}, {}", vc2, vi, len64));
                self.emit_terminator(format!("br i1 {}, label %{}, label %{}", vc2, vb, vd));
                self.set_block(vb.clone());
                let vs = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr {}, ptr {}, i64 {}", vs, elem_ir, data, vi));
                let vv = self.fresh_temp();
                self.emit_instr(format!("{} = load {}, ptr {}, align {}", vv, elem_ir, vs, elem_align));
                let vfv = self.emit_to_f64(vv, elem_ty)?;
                let diff = self.fresh_temp();
                self.emit_instr(format!("{} = fsub double {}, {}", diff, vfv, mean_safe));
                let sq = self.fresh_temp();
                self.emit_instr(format!("{} = fmul double {}, {}", sq, diff, diff));
                let css = self.fresh_temp();
                self.emit_instr(format!("{} = load double, ptr {}, align 8", css, ss_ptr));
                let nss = self.fresh_temp();
                self.emit_instr(format!("{} = fadd double {}, {}", nss, css, sq));
                self.emit_instr(format!("store double {}, ptr {}, align 8", nss, ss_ptr));
                let vni = self.fresh_temp();
                self.emit_instr(format!("{} = add nsw i64 {}, 1", vni, vi));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", vni, idx_ptr));
                self.emit_terminator(format!("br label %{}", vc));
                self.set_block(vd.clone());
                let ss_total = self.fresh_temp();
                self.emit_instr(format!("{} = load double, ptr {}, align 8", ss_total, ss_ptr));
                let variance = self.fresh_temp();
                self.emit_instr(format!("{} = fdiv double {}, {}", variance, ss_total, flen));
                let var_safe = self.fresh_temp();
                self.emit_instr(format!("{} = select i1 {}, double 0.000000e+00, double {}", var_safe, is_zero_len, variance));
                if name == "stat_std_dev" {
                    self.externs.insert("declare double @llvm.sqrt.f64(double)".to_string());
                    let sd = self.fresh_temp();
                    self.emit_instr(format!("{} = call double @llvm.sqrt.f64(double {})", sd, var_safe));
                    (sd, Type::F64)
                } else {
                    (var_safe, Type::F64)
                }
            }
            "list_append" => {
                if arguments.len() < 2 {
                    return Err(unsupported(self.function, "list_append requires 2 args".to_string()));
                }
                let (hdr, ty) = self.emit_expression(&arguments[0], None)?;
                let Type::List(elem) = ty else {
                    return Err(unsupported(self.function, "list_append requires a list".to_string()));
                };
                let elem_ty = elem.ty();
                let elem_ir = llvm_type(elem_ty).map_err(|_| {
                    unsupported(self.function, "unsupported list_append element type".to_string())
                })?;
                let elem_sz = elem_byte_size(elem);
                let elem_align = align_of(elem_ty);
                let (new_val, new_val_ty) = self.emit_expression(&arguments[1], Some(elem_ty))?;
                let new_val_c = self.coerce_to_type(new_val, new_val_ty, elem_ty)?;
                // load len and cap from header (len at 0, cap at 8, data ptr at 16)
                self.externs.insert("declare ptr @realloc(ptr, i64)".to_string());
                let cur_len = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", cur_len, hdr));
                let cap_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 8", cap_slot, hdr));
                let cur_cap = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", cur_cap, cap_slot));
                let data_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 16", data_slot, hdr));
                let data_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = load ptr, ptr {}, align 8", data_ptr, data_slot));
                // check if resize needed
                let need_grow = self.fresh_temp();
                self.emit_instr(format!("{} = icmp sge i64 {}, {}", need_grow, cur_len, cur_cap));
                let grow_b = self.fresh_block("list_append.grow");
                let insert_b = self.fresh_block("list_append.insert");
                let new_data_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca ptr, align 8", new_data_ptr));
                self.emit_instr(format!("store ptr {}, ptr {}, align 8", data_ptr, new_data_ptr));
                let new_cap_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca i64, align 8", new_cap_ptr));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", cur_cap, new_cap_ptr));
                self.emit_terminator(format!("br i1 {}, label %{}, label %{}", need_grow, grow_b, insert_b));
                self.set_block(grow_b.clone());
                let new_cap = self.fresh_temp();
                let two = self.fresh_temp();
                self.emit_instr(format!("{} = add i64 {}, 1", two, cur_cap));
                self.emit_instr(format!("{} = mul i64 {}, 2", new_cap, two));
                let new_bytes = self.fresh_temp();
                self.emit_instr(format!("{} = mul i64 {}, {}", new_bytes, new_cap, elem_sz as i64));
                let old_dp = self.fresh_temp();
                self.emit_instr(format!("{} = load ptr, ptr {}, align 8", old_dp, new_data_ptr));
                let realloced = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @realloc(ptr {}, i64 {})", realloced, old_dp, new_bytes));
                self.emit_instr(format!("store ptr {}, ptr {}, align 8", realloced, new_data_ptr));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", new_cap, new_cap_ptr));
                self.emit_terminator(format!("br label %{}", insert_b));
                self.set_block(insert_b.clone());
                let final_dp = self.fresh_temp();
                self.emit_instr(format!("{} = load ptr, ptr {}, align 8", final_dp, new_data_ptr));
                let final_cap = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", final_cap, new_cap_ptr));
                // store new element
                let slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr {}, ptr {}, i64 {}", slot, elem_ir, final_dp, cur_len));
                self.emit_instr(format!("store {} {}, ptr {}, align {}", elem_ir, new_val_c, slot, elem_align));
                // update len (+1) and cap
                let new_len = self.fresh_temp();
                self.emit_instr(format!("{} = add i64 {}, 1", new_len, cur_len));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", new_len, hdr));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", final_cap, cap_slot));
                self.emit_instr(format!("store ptr {}, ptr {}, align 8", final_dp, data_slot));
                (hdr, Type::List(elem))
            }
            "map_contains" => {
                if arguments.len() < 2 {
                    return Err(unsupported(self.function, "map_contains requires 2 args".to_string()));
                }
                let (hdr, _ty) = self.emit_expression(&arguments[0], None)?;
                let (key, _) = self.emit_expression(&arguments[1], Some(Type::Str))?;
                // map header: len(i64) at 0, cap(i64) at 8, keys(ptr) at 16, vals(ptr) at 24
                let len64 = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", len64, hdr));
                let keys_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 16", keys_slot, hdr));
                let keys = self.fresh_temp();
                self.emit_instr(format!("{} = load ptr, ptr {}, align 8", keys, keys_slot));
                self.externs.insert("declare i32 @strcmp(ptr noundef, ptr noundef)".to_string());
                let found_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca i1, align 1", found_ptr));
                self.emit_instr(format!("store i1 false, ptr {}, align 1", found_ptr));
                let idx_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca i64, align 8", idx_ptr));
                self.emit_instr(format!("store i64 0, ptr {}, align 8", idx_ptr));
                let lc = self.fresh_block("map_contains.cond");
                let lb = self.fresh_block("map_contains.body");
                let ld = self.fresh_block("map_contains.done");
                self.emit_terminator(format!("br label %{}", lc));
                self.set_block(lc.clone());
                let ci = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", ci, idx_ptr));
                let already = self.fresh_temp();
                self.emit_instr(format!("{} = load i1, ptr {}, align 1", already, found_ptr));
                let not_done = self.fresh_temp();
                self.emit_instr(format!("{} = icmp slt i64 {}, {}", not_done, ci, len64));
                let keep = self.fresh_temp();
                let neg_found = self.fresh_temp();
                self.emit_instr(format!("{} = xor i1 {}, true", neg_found, already));
                self.emit_instr(format!("{} = and i1 {}, {}", keep, not_done, neg_found));
                self.emit_terminator(format!("br i1 {}, label %{}, label %{}", keep, lb, ld));
                self.set_block(lb.clone());
                let kslot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr ptr, ptr {}, i64 {}", kslot, keys, ci));
                let kptr = self.fresh_temp();
                self.emit_instr(format!("{} = load ptr, ptr {}, align 8", kptr, kslot));
                let cmp = self.fresh_temp();
                self.emit_instr(format!("{} = call i32 @strcmp(ptr {}, ptr {})", cmp, kptr, key));
                let eq = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq i32 {}, 0", eq, cmp));
                self.emit_instr(format!("store i1 {}, ptr {}, align 1", eq, found_ptr));
                let next_i = self.fresh_temp();
                self.emit_instr(format!("{} = add nsw i64 {}, 1", next_i, ci));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", next_i, idx_ptr));
                self.emit_terminator(format!("br label %{}", lc));
                self.set_block(ld.clone());
                let result = self.fresh_temp();
                self.emit_instr(format!("{} = load i1, ptr {}, align 1", result, found_ptr));
                (result, Type::Bool)
            }
            "str_to_int" => {
                if arguments.is_empty() {
                    return Err(unsupported(self.function, "str_to_int requires 1 arg".to_string()));
                }
                let (val, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                self.externs.insert("declare i64 @atoll(ptr noundef)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @atoll(ptr {})", t, val));
                let t32 = self.fresh_temp();
                self.emit_instr(format!("{} = trunc i64 {} to i32", t32, t));
                (t32, Type::I32)
            }
            "str_to_float" => {
                if arguments.is_empty() {
                    return Err(unsupported(self.function, "str_to_float requires 1 arg".to_string()));
                }
                let (val, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                self.externs.insert("declare double @atof(ptr noundef)".to_string());
                let t = self.fresh_temp();
                self.emit_instr(format!("{} = call double @atof(ptr {})", t, val));
                (t, Type::F64)
            }
            "math_gcd" => {
                if arguments.len() < 2 {
                    return Err(unsupported(self.function, "math_gcd requires 2 args".to_string()));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::I64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::I64))?;
                let a64 = self.emit_to_i64(a, ta)?;
                let b64 = self.emit_to_i64(b, tb)?;
                // iterative GCD using alloca'd loop
                let ap = self.fresh_temp();
                let bp = self.fresh_temp();
                self.emit_instr(format!("{} = alloca i64, align 8", ap));
                self.emit_instr(format!("{} = alloca i64, align 8", bp));
                self.externs.insert("declare i64 @llvm.abs.i64(i64, i1)".to_string());
                let abs_a = self.fresh_temp();
                let abs_b = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @llvm.abs.i64(i64 {}, i1 false)", abs_a, a64));
                self.emit_instr(format!("{} = call i64 @llvm.abs.i64(i64 {}, i1 false)", abs_b, b64));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", abs_a, ap));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", abs_b, bp));
                let gcd_cond = self.fresh_block("gcd.cond");
                let gcd_body = self.fresh_block("gcd.body");
                let gcd_done = self.fresh_block("gcd.done");
                self.emit_terminator(format!("br label %{}", gcd_cond));
                self.set_block(gcd_cond.clone());
                let bv = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", bv, bp));
                let bne = self.fresh_temp();
                self.emit_instr(format!("{} = icmp ne i64 {}, 0", bne, bv));
                self.emit_terminator(format!("br i1 {}, label %{}, label %{}", bne, gcd_body, gcd_done));
                self.set_block(gcd_body.clone());
                let av2 = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", av2, ap));
                let bv2 = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", bv2, bp));
                let rem = self.fresh_temp();
                self.emit_instr(format!("{} = srem i64 {}, {}", rem, av2, bv2));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", bv2, ap));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", rem, bp));
                self.emit_terminator(format!("br label %{}", gcd_cond));
                self.set_block(gcd_done.clone());
                let result = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", result, ap));
                (result, Type::I64)
            }
            "math_lcm" => {
                if arguments.len() < 2 {
                    return Err(unsupported(self.function, "math_lcm requires 2 args".to_string()));
                }
                let (a, ta) = self.emit_expression(&arguments[0], Some(Type::I64))?;
                let (b, tb) = self.emit_expression(&arguments[1], Some(Type::I64))?;
                let a64 = self.emit_to_i64(a, ta)?;
                let b64 = self.emit_to_i64(b, tb)?;
                self.externs.insert("declare i64 @llvm.abs.i64(i64, i1)".to_string());
                let abs_a = self.fresh_temp();
                let abs_b = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @llvm.abs.i64(i64 {}, i1 false)", abs_a, a64));
                self.emit_instr(format!("{} = call i64 @llvm.abs.i64(i64 {}, i1 false)", abs_b, b64));
                // gcd loop
                let ap = self.fresh_temp();
                let bp = self.fresh_temp();
                self.emit_instr(format!("{} = alloca i64, align 8", ap));
                self.emit_instr(format!("{} = alloca i64, align 8", bp));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", abs_a, ap));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", abs_b, bp));
                let lc2 = self.fresh_block("lcm.gcd.cond");
                let lb2 = self.fresh_block("lcm.gcd.body");
                let ld2 = self.fresh_block("lcm.gcd.done");
                self.emit_terminator(format!("br label %{}", lc2));
                self.set_block(lc2.clone());
                let bv = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", bv, bp));
                let bne = self.fresh_temp();
                self.emit_instr(format!("{} = icmp ne i64 {}, 0", bne, bv));
                self.emit_terminator(format!("br i1 {}, label %{}, label %{}", bne, lb2, ld2));
                self.set_block(lb2.clone());
                let av2 = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", av2, ap));
                let bv2 = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", bv2, bp));
                let rem = self.fresh_temp();
                self.emit_instr(format!("{} = srem i64 {}, {}", rem, av2, bv2));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", bv2, ap));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", rem, bp));
                self.emit_terminator(format!("br label %{}", lc2));
                self.set_block(ld2.clone());
                let gcd_v = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", gcd_v, ap));
                // lcm = abs_a / gcd * abs_b (avoid overflow: divide first)
                let is_zero_gcd = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq i64 {}, 0", is_zero_gcd, gcd_v));
                let div_b = self.fresh_block("lcm.div");
                let zero_b = self.fresh_block("lcm.zero");
                let mrg_b = self.fresh_block("lcm.merge");
                let res_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca i64, align 8", res_ptr));
                self.emit_terminator(format!("br i1 {}, label %{}, label %{}", is_zero_gcd, zero_b, div_b));
                self.set_block(zero_b.clone());
                self.emit_instr(format!("store i64 0, ptr {}, align 8", res_ptr));
                self.emit_terminator(format!("br label %{}", mrg_b));
                self.set_block(div_b.clone());
                let q = self.fresh_temp();
                self.emit_instr(format!("{} = sdiv i64 {}, {}", q, abs_a, gcd_v));
                let lcm_v = self.fresh_temp();
                self.emit_instr(format!("{} = mul i64 {}, {}", lcm_v, q, abs_b));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", lcm_v, res_ptr));
                self.emit_terminator(format!("br label %{}", mrg_b));
                self.set_block(mrg_b.clone());
                let result = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", result, res_ptr));
                (result, Type::I64)
            }
            n if Self::is_ui_widget(n) => {
                let label = if !arguments.is_empty() {
                    if let Expression::String(s, _) = &arguments[0] {
                        s.clone()
                    } else {
                        "widget".to_string()
                    }
                } else {
                    "widget".to_string()
                };
                let widget_name = n.trim_start_matches("ui_");
                let xml = format!("<{widget_name} label=\"{label}\" />");
                let sym = self.intern_string(&xml);
                (sym, Type::Str)
            }
            _ => return Ok(None),
        };
        Ok(Some(Some(handled)))
    }

    fn is_ui_widget(name: &str) -> bool {
        if name.starts_with("ui_") {
            return true;
        }
        matches!(
            name,
            "scaffold"
                | "app_bar"
                | "nav_bar"
                | "nav_rail"
                | "drawer"
                | "bottom_nav"
                | "fab"
                | "elevated_button"
                | "text_button"
                | "icon_button"
                | "outlined_button"
                | "chip"
                | "badge"
                | "tooltip"
                | "snackbar"
                | "banner"
                | "dialog"
                | "alert_dialog"
                | "bottom_sheet"
                | "modal"
                | "popup_menu"
                | "context_menu"
                | "menu_anchor"
                | "text_field"
                | "text_input"
                | "search_bar"
                | "slider"
                | "toggle"
                | "switch"
                | "checkbox"
                | "radio"
                | "dropdown"
                | "select"
                | "date_picker"
                | "time_picker"
                | "color_picker"
                | "file_picker"
                | "range_slider"
                | "row"
                | "col"
                | "column"
                | "stack"
                | "wrap"
                | "flex"
                | "expanded"
                | "flexible"
                | "spacer"
                | "padding"
                | "margin"
                | "center"
                | "align"
                | "positioned"
                | "constrained"
                | "sized_box"
                | "framed_box"
                | "decorated_box"
                | "clipped_box"
                | "overflow_box"
                | "list_view"
                | "grid_view"
                | "table"
                | "data_table"
                | "reorderable_list"
                | "pagination"
                | "virtual_scroll"
                | "lazy_list"
                | "sliver_list"
                | "sliver_grid"
                | "image"
                | "svg"
                | "icon"
                | "avatar"
                | "placeholder"
                | "thumbnail"
                | "video"
                | "text"
                | "rich_text"
                | "heading"
                | "caption"
                | "label"
                | "markdown"
                | "card"
                | "tile"
                | "list_tile"
                | "expansion_tile"
                | "panel"
                | "divider"
                | "tab_bar"
                | "tab_view"
                | "stepper"
                | "timeline"
                | "carousel"
                | "pager"
                | "chart_line"
                | "chart_bar"
                | "chart_pie"
                | "chart_scatter"
                | "chart_area"
                | "chart_radar"
                | "chart_gauge"
                | "chart_heatmap"
                | "chart_candlestick"
                | "chart_tree"
                | "map_view"
                | "map_marker"
                | "map_polyline"
                | "map_polygon"
                | "animation"
                | "lottie"
                | "hero"
                | "transition"
                | "page_route"
                | "shimmer"
                | "skeleton"
                | "progress_indicator"
                | "circular_progress"
                | "linear_progress"
                | "gesture_detector"
                | "draggable"
                | "drag_target"
                | "interactive_viewer"
                | "scroll_view"
                | "single_child_scroll"
                | "nested_scroll"
                | "scroll_controller"
                | "app_lifecycle"
                | "platform_channel"
                | "web_view"
                | "camera_view"
                | "ar_view"
                | "notification"
                | "permission_handler"
                | "biometric_auth"
                | "nfc_reader"
                | "ble_scanner"
                | "wifi_info"
                | "gps_location"
                | "accelerometer"
                | "gyroscope"
                | "audio_player"
                | "video_player"
                | "media_picker"
                | "document_scanner"
                | "qr_scanner"
                | "barcode_reader"
                | "signature_pad"
                | "canvas"
                | "paint"
                | "shader"
                | "blur"
                | "shadow"
                | "gradient"
                | "backdrop_filter"
                | "opacity"
                | "transform"
                | "rotate"
                | "scale"
                | "translate"
                | "skew"
                | "perspective"
                | "theme"
                | "dark_mode"
                | "responsive"
                | "breakpoint"
                | "layout_builder"
        )
    }
}

fn definitely_terminates(statements: &[Statement]) -> bool {
    match statements.last() {
        Some(Statement::Return { .. } | Statement::Break { .. } | Statement::Continue { .. }) => {
            true
        }
        Some(Statement::If {
            then_branch,
            else_branch,
            ..
        }) => definitely_terminates(then_branch) && definitely_terminates(else_branch),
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
        Type::Str | Type::List(_) | Type::Map(_) | Type::Record(_) | Type::Enum(_) => Ok("ptr"),
        _ => Err(()),
    }
}

fn align_of(ty: Type) -> usize {
    match ty {
        Type::I32 | Type::U32 | Type::F32 => 4,
        Type::I64 | Type::U64 | Type::F64 => 8,
        Type::Bool => 1,
        Type::Str | Type::List(_) | Type::Map(_) | Type::Record(_) | Type::Enum(_) => 8,
        _ => 1,
    }
}

fn elem_byte_size(elem: ElementType) -> usize {
    match elem {
        ElementType::I32 | ElementType::U32 | ElementType::F32 => 4,
        ElementType::Bool => 1,
        _ => 8,
    }
}

fn int_bits(ty: Type) -> u32 {
    match ty {
        Type::I32 | Type::U32 => 32,
        Type::I64 | Type::U64 => 64,
        _ => 0,
    }
}
fn signed_min(ty: Type) -> i128 {
    match ty {
        Type::I32 => i32::MIN as i128,
        Type::I64 => i64::MIN as i128,
        _ => 0,
    }
}
fn signed_max(ty: Type) -> i128 {
    match ty {
        Type::I32 => i32::MAX as i128,
        Type::I64 => i64::MAX as i128,
        _ => 0,
    }
}
fn unsigned_max(ty: Type) -> u128 {
    match ty {
        Type::U32 => u32::MAX as u128,
        Type::I32 => u32::MAX as u128,
        Type::U64 | Type::I64 => u64::MAX as u128,
        _ => 0,
    }
}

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
    if v.is_nan() {
        return "0x7FF8000000000000".to_string();
    }
    if v.is_infinite() {
        return if v.is_sign_positive() {
            "0x7FF0000000000000"
        } else {
            "0xFFF0000000000000"
        }
        .to_string();
    }
    // Use hex float representation for exact LLVM IR round-trip
    let bits = v.to_bits();
    format!("0x{:016X}", bits)
}
fn format_float_f32(v: f32) -> String {
    if v.is_nan() {
        return "0x7FF8000000000000".to_string();
    }
    if v.is_infinite() {
        return if v.is_sign_positive() {
            "0x7FF0000000000000"
        } else {
            "0xFFF0000000000000"
        }
        .to_string();
    }
    // LLVM IR textual format expects float constants as double-precision hex
    format!("0x{:016X}", (v as f64).to_bits())
}
fn sanitize_symbol(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "_".to_string()
    } else {
        out
    }
}

fn block_sort_key(name: &str) -> (usize, String) {
    // names like "if.then.3" - sort by trailing number if present
    if let Some(pos) = name.rfind('.') {
        if let Ok(n) = name[pos + 1..].parse::<usize>() {
            return (n, name[..pos].to_string());
        }
    }
    (usize::MAX, name.to_string())
}

fn emit_object(ir: &str, target_triple: &str) -> Result<Vec<u8>, String> {
    let llc = find_llc().ok_or_else(|| {
        "LLVM backend requires 'llc' but it was not found. Install LLVM or add llc to PATH (LLVM tools from rustup are supported).".to_string()
    })?;

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    // Compiles running at once (threads, tests) can read the same clock tick, so a counter keeps
    // each one's folder apart; otherwise one removes the other's object before it is read.
    static EMITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = EMITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("lumex-llvm-{}-{}-{}", pid, stamp, seq));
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

    let output = cmd
        .output()
        .map_err(|e| format!("failed to run llc '{}': {e}", llc.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let _ = fs::remove_dir_all(&dir);
        return Err(format!(
            "llc failed for target '{target_triple}': {}{}",
            stderr.trim(),
            if stdout.trim().is_empty() {
                "".to_string()
            } else {
                format!("\n{}", stdout.trim())
            }
        ));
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
            if p.is_file() {
                return Some(p);
            }
        }
    }
    // PATH
    if let Some(p) = which("llc") {
        return Some(p);
    }
    // rustup llvm-tools
    if let Some(home) = home_dir() {
        let rustup = home.join(".rustup").join("toolchains");
        if let Ok(entries) = fs::read_dir(&rustup) {
            let mut candidates: Vec<PathBuf> = Vec::new();
            for entry in entries.flatten() {
                let bin = entry.path().join("lib").join("rustlib");
                if let Ok(rustlibs) = fs::read_dir(&bin) {
                    for rl in rustlibs.flatten() {
                        let p = rl.path().join("bin").join(if cfg!(windows) {
                            "llc.exe"
                        } else {
                            "llc"
                        });
                        if p.is_file() {
                            candidates.push(p);
                        }
                    }
                }
            }
            candidates.sort();
            if let Some(p) = candidates.into_iter().next() {
                return Some(p);
            }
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
    for c in common {
        let p = PathBuf::from(c);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn which(name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) {
        format!("{}.exe", name)
    } else {
        name.to_string()
    };
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let p = dir.join(&exe);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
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

    #[test]
    fn lowers_strings_and_builtins_in_native_codegen() {
        let src = r#"pubx fnx main() : lx_i32 {
    let msg: lx_str = "hello" + " world"
    let n: lx_i32 = str_len(msg)
    let ke: lx_f64 = phys_kinetic_energy(10.0, 2.0)
    let root: lx_f64 = math_sqrt(16.0)
    let floor: lx_f64 = math_floor(2.8)
    let ceil: lx_f64 = math_ceil(2.2)
    let rounded: lx_f64 = math_round(2.5)
    let tangent: lx_f64 = math_tan(0.5)
    let log10: lx_f64 = math_log10(100.0)
    let angle: lx_f64 = math_atan2(1.0, 1.0)
    let mixed: lx_f64 = math_lerp(1.0, 3.0, 0.5)
    let plat: lx_str = platform_name()
    print(n)
    print(ke)
    print(root)
    print(plat)
    giv n
}
"#;
        let res =
            crate::compiler::compile_project(src, &std::collections::HashMap::new(), "Windows");
        assert!(res.success, "compile failed: {:?}", res.diagnostics);
        assert_eq!(
            res.native_codegen_status, "emitted",
            "expected native object emission, got diagnostics: {:?}",
            res.native_diagnostics
        );
        assert!(res.output_binary_size_bytes > 0);
    }

    #[test]
    fn lowers_lists_foreach_and_stats_in_native_codegen() {
        let src = r#"pubx fnx main() : lx_i32 {
    mutv nums: lx_list<lx_i32> = [10, 20, 30]
    nums[1] = 25
    mutv sum: lx_i32 = 0
    for x in nums {
        sum = sum + x
    }
    let m: lx_f64 = stat_mean([10.0, 20.0, 30.0])
    let c: lx_f64 = phys_const("c")
    print(m)
    print(c)
    giv sum + list_len(nums)
}
"#;
        let res =
            crate::compiler::compile_project(src, &std::collections::HashMap::new(), "Windows");
        assert!(res.success, "compile failed: {:?}", res.diagnostics);
        assert_eq!(
            res.native_codegen_status, "emitted",
            "expected native object emission, got diagnostics: {:?}",
            res.native_diagnostics
        );
        assert!(res.output_binary_size_bytes > 0);
    }

    #[test]
    fn lowers_string_library_in_native_codegen() {
        let src = r#"pubx fnx main() : lx_i32 {
    let s: lx_str = "Hello Lumex SDK"
    let has_lumex: lx_bool = str_contains(s, "Lumex")
    let starts: lx_bool = str_starts_with(s, "Hello")
    let ends: lx_bool = str_ends_with(s, "SDK")
    let sub: lx_str = str_slice(s, 6, 11)
    let rep: lx_str = str_replace(sub, "Lumex", "Lumex!")
    print(rep)
    if has_lumex && starts && ends {
        giv str_len(rep)
    }
    giv 0
}
"#;
        let res =
            crate::compiler::compile_project(src, &std::collections::HashMap::new(), "Windows");
        assert!(res.success, "compile failed: {:?}", res.diagnostics);
        assert_eq!(
            res.native_codegen_status, "emitted",
            "expected native object emission, got diagnostics: {:?}",
            res.native_diagnostics
        );
        assert!(res.output_binary_size_bytes > 0);
    }

    #[test]
    fn lowers_struct_field_access_in_native_codegen() {
        let src = r#"struct Point {
    x: lx_i32
    y: lx_i32
}

pubx fnx main() : lx_i32 {
    mutv p: Point = Point(10, 20)
    p.x = 15
    giv p.x + p.y
}
"#;
        let res =
            crate::compiler::compile_project(src, &std::collections::HashMap::new(), "Windows");
        assert!(res.success, "compile failed: {:?}", res.diagnostics);
        assert_eq!(
            res.native_codegen_status, "emitted",
            "expected native object emission, got diagnostics: {:?}",
            res.native_diagnostics
        );
        assert!(res.output_binary_size_bytes > 0);
    }

    #[test]
    fn lowers_match_statement_in_native_codegen() {
        let src = r#"lx_enum Status {
    Ok(lx_i32)
    Err(lx_i32)
}

pubx fnx main() : lx_i32 {
    let s: Status = Status::Ok(42)
    mutv out: lx_i32 = 0
    match s {
        Ok(v) => { out = v }
        Err(e) => { out = e }
    }
    giv out
}
"#;
        let res =
            crate::compiler::compile_project(src, &std::collections::HashMap::new(), "Windows");
        assert!(res.success, "compile failed: {:?}", res.diagnostics);
        assert_eq!(
            res.native_codegen_status, "emitted",
            "expected native object emission, got diagnostics: {:?}",
            res.native_diagnostics
        );
        assert!(res.output_binary_size_bytes > 0);
    }

    #[test]
    fn lowers_map_literals_in_native_codegen() {
        let src = r#"pubx fnx main() : lx_i32 {
    let items: lx_map<lx_str, lx_i32> = {"a": 1, "b": 2}
    giv map_len(items)
}
"#;
        let res =
            crate::compiler::compile_project(src, &std::collections::HashMap::new(), "Windows");
        assert!(res.success, "compile failed: {:?}", res.diagnostics);
        assert_eq!(
            res.native_codegen_status, "emitted",
            "expected native object emission, got diagnostics: {:?}",
            res.native_diagnostics
        );
        assert!(res.output_binary_size_bytes > 0);
    }
}
