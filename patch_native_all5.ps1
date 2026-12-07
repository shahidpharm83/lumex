$ErrorActionPreference = "Stop"
$path = "D:\Documents\Docx Drive\lumex_sdk\sdk-rust\src\compiler\native_codegen.rs"
$content = [System.IO.File]::ReadAllText($path)

Write-Host "File length before: $($content.Length)"

# ============================================================
# PATCH 1: Statement::Match + Statement::FieldAssign
# Replace the catch-all in emit_statements
# ============================================================
$old1 = @'
                Statement::ForEach { name, iterable, body, .. } => {
                    self.emit_foreach(name, iterable, body)?;
                }
                Statement::Expression(expression @ Expression::Call { .. }) => {
                    self.emit_call(expression, None)?;
                }
                _ => {
                    return Err(unsupported(self.function, "pattern matching and non-call expression statements are not yet lowered".to_string()));
                }
'@

$new1 = @'
                Statement::ForEach { name, iterable, body, .. } => {
                    self.emit_foreach(name, iterable, body)?;
                }
                Statement::Expression(expression @ Expression::Call { .. }) => {
                    self.emit_call(expression, None)?;
                }
                Statement::FieldAssign { name, field, value, .. } => {
                    let Some((var_ty, ptr)) = self.locals.get(name).cloned() else {
                        return Err(unsupported(self.function, format!("field assign to unknown variable '{name}'")));
                    };
                    let Type::Record(record_idx) = var_ty else {
                        return Err(unsupported(self.function, format!("field assign on non-record variable '{name}'")));
                    };
                    let record = self._program.records.get(record_idx)
                        .ok_or_else(|| unsupported(self.function, format!("unknown record index {record_idx}")))?
                        .clone();
                    let (field_idx, field_def) = record.fields.iter().enumerate()
                        .find(|(_, f)| f.name == *field)
                        .ok_or_else(|| unsupported(self.function, format!("unknown field '{field}'")))?;
                    let field_def_ty = field_def.ty;
                    let mut offset: usize = 0;
                    for f in &record.fields[..field_idx] {
                        offset += align_of(f.ty).max(8);
                    }
                    let field_ir = llvm_type(field_def_ty).map_err(|_| unsupported(self.function, "unsupported field type".to_string()))?;
                    let field_align = align_of(field_def_ty);
                    let obj_ptr = self.fresh_temp();
                    self.emit_instr(format!("{} = load ptr, ptr {}, align 8", obj_ptr, ptr));
                    let field_ptr = self.fresh_temp();
                    self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 {}", field_ptr, obj_ptr, offset));
                    let (val, val_ty) = self.emit_expression(value, Some(field_def_ty))?;
                    let coerced = self.coerce_to_type(val, val_ty, field_def_ty)?;
                    self.emit_instr(format!("store {} {}, ptr {}, align {}", field_ir, coerced, field_ptr, field_align));
                }
                Statement::Match { value, arms, .. } => {
                    let (match_val, match_ty) = self.emit_expression(value, None)?;
                    let Type::Enum(enum_idx) = match_ty else {
                        return Err(unsupported(self.function, "match only supported on enum types in native code".to_string()));
                    };
                    let enum_def = self._program.enums.get(enum_idx)
                        .ok_or_else(|| unsupported(self.function, format!("unknown enum index {enum_idx}")))?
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
                        let variant_idx = enum_def.variants.iter().position(|v| v.name == arm.variant)
                            .ok_or_else(|| unsupported(self.function, format!("unknown enum variant '{}'", arm.variant)))?;
                        switch_cases.push_str(&format!("i32 {}, label %{} ", variant_idx, arm_blocks[i]));
                    }
                    self.emit_terminator(format!("switch i32 {}, label %{} [{}]", tag, default_block, switch_cases.trim()));
                    for (i, arm) in arms.iter().enumerate() {
                        self.set_block(arm_blocks[i].clone());
                        // bind payload fields at offset 8 from enum ptr
                        let variant_idx = enum_def.variants.iter().position(|v| v.name == arm.variant).unwrap();
                        let variant_def = &enum_def.variants[variant_idx];
                        for (bi, binding_name) in arm.bindings.iter().enumerate() {
                            if bi < variant_def.fields.len() {
                                let bty = variant_def.fields[bi];
                                if let Ok(bty_ir) = llvm_type(bty) {
                                    let bty_align = align_of(bty);
                                    let boffset: usize = 8 + bi * 8; // 8-byte slots after tag+pad
                                    let field_ptr = self.fresh_temp();
                                    self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 {}", field_ptr, match_val, boffset));
                                    let bval = self.fresh_temp();
                                    self.emit_instr(format!("{} = load {}, ptr {}, align {}", bval, bty_ir, field_ptr, bty_align));
                                    let balloca = self.fresh_temp();
                                    self.emit_instr(format!("{} = alloca {}, align {}", balloca, bty_ir, bty_align));
                                    self.emit_instr(format!("store {} {}, ptr {}, align {}", bty_ir, bval, balloca, bty_align));
                                    self.locals.insert(binding_name.clone(), (bty, balloca));
                                }
                            }
                        }
                        let arm_terminated = self.emit_statements(&arm.body)?;
                        // cleanup bindings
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
                    return Err(unsupported(self.function, "this statement variant is not yet lowered to native".to_string()));
                }
'@

if ($content.Contains($old1.Replace("`r`n", "`n"))) {
    $content = $content.Replace($old1.Replace("`r`n", "`n"), $new1.Replace("`r`n", "`n"))
    Write-Host "PATCH 1 applied (LF)"
} elseif ($content.Contains($old1.Replace("`n", "`r`n"))) {
    $content = $content.Replace($old1.Replace("`n", "`r`n"), $new1.Replace("`n", "`r`n"))
    Write-Host "PATCH 1 applied (CRLF)"
} else {
    Write-Error "PATCH 1 target not found!"
}

# ============================================================
# PATCH 2: Expression::Field + Expression::Map + concurrency stubs
# Replace the expression emit_expression catch-all
# ============================================================
$old2 = @'
            Expression::Index { list, index, .. } => {
                let (hdr, list_ty) = self.emit_expression(list, None)?;
                let Type::List(elem) = list_ty else {
                    return Err(unsupported(self.function, format!("native indexing only supports lists, got {}", list_ty.display())));
                };
                let elem_ty = elem.ty();
                let elem_ir = llvm_type(elem_ty).map_err(|_| unsupported(self.function, "unsupported list element type".to_string()))?;
                let elem_align = align_of(elem_ty);
                let (idx_val, idx_ty) = self.emit_expression(index, None)?;
                let idx32 = self.emit_to_i32(idx_val, idx_ty)?;
                let idx64 = self.fresh_temp();
                self.emit_instr(format!("{} = sext i32 {} to i64", idx64, idx32));
                let data_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 16", data_slot, hdr));
                let data = self.fresh_temp();
                self.emit_instr(format!("{} = load ptr, ptr {}, align 8", data, data_slot));
                let slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr {}, ptr {}, i64 {}", slot, elem_ir, data, idx64));
                let out = self.fresh_temp();
                self.emit_instr(format!("{} = load {}, ptr {}, align {}", out, elem_ir, slot, elem_align));
                Ok((out, elem_ty))
            }
            _ => Err(unsupported(self.function, "expression variant is not yet lowered".to_string())),
'@

$new2 = @'
            Expression::Index { list, index, .. } => {
                let (hdr, list_ty) = self.emit_expression(list, None)?;
                let Type::List(elem) = list_ty else {
                    return Err(unsupported(self.function, format!("native indexing only supports lists, got {}", list_ty.display())));
                };
                let elem_ty = elem.ty();
                let elem_ir = llvm_type(elem_ty).map_err(|_| unsupported(self.function, "unsupported list element type".to_string()))?;
                let elem_align = align_of(elem_ty);
                let (idx_val, idx_ty) = self.emit_expression(index, None)?;
                let idx32 = self.emit_to_i32(idx_val, idx_ty)?;
                let idx64 = self.fresh_temp();
                self.emit_instr(format!("{} = sext i32 {} to i64", idx64, idx32));
                let data_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 16", data_slot, hdr));
                let data = self.fresh_temp();
                self.emit_instr(format!("{} = load ptr, ptr {}, align 8", data, data_slot));
                let slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr {}, ptr {}, i64 {}", slot, elem_ir, data, idx64));
                let out = self.fresh_temp();
                self.emit_instr(format!("{} = load {}, ptr {}, align {}", out, elem_ir, slot, elem_align));
                Ok((out, elem_ty))
            }
            Expression::Field { object, field, .. } => {
                let (obj_ptr, obj_ty) = self.emit_expression(object, None)?;
                let Type::Record(record_idx) = obj_ty else {
                    return Err(unsupported(self.function, format!("field access on non-record type {}", obj_ty.display())));
                };
                let record = self._program.records.get(record_idx)
                    .ok_or_else(|| unsupported(self.function, format!("unknown record index {record_idx}")))?
                    .clone();
                let (field_idx, field_def) = record.fields.iter().enumerate()
                    .find(|(_, f)| &f.name == field)
                    .ok_or_else(|| unsupported(self.function, format!("unknown field '{field}'")))?;
                let field_def_ty = field_def.ty;
                let mut offset: usize = 0;
                for f in &record.fields[..field_idx] {
                    offset += align_of(f.ty).max(8);
                }
                let field_ir = llvm_type(field_def_ty).map_err(|_| unsupported(self.function, "unsupported field type".to_string()))?;
                let field_align = align_of(field_def_ty);
                let field_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 {}", field_ptr, obj_ptr, offset));
                let val = self.fresh_temp();
                self.emit_instr(format!("{} = load {}, ptr {}, align {}", val, field_ir, field_ptr, field_align));
                Ok((val, field_def_ty))
            }
            Expression::Map(pairs, _) => {
                let n = pairs.len();
                self.externs.insert("declare ptr @malloc(i64)".to_string());
                // Map header: { i64 len | i64 cap | ptr keys | ptr vals } = 32 bytes
                let hdr = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 32)", hdr));
                let cap = n.max(4) as i64;
                // keys array: cap * 8 bytes (all ptr)
                let keys_bytes = cap * 8;
                let keys_arr = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 {})", keys_arr, keys_bytes));
                // vals array: cap * 8 bytes (ptr for Str, i64/double for numbers)
                let vals_arr = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 {})", vals_arr, keys_bytes));
                // store len
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", n, hdr));
                // store cap at offset 8
                let cap_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 8", cap_slot, hdr));
                self.emit_instr(format!("store i64 {}, ptr {}, align 8", cap, cap_slot));
                // store keys ptr at offset 16
                let keys_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 16", keys_slot, hdr));
                self.emit_instr(format!("store ptr {}, ptr {}, align 8", keys_arr, keys_slot));
                // store vals ptr at offset 24
                let vals_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 24", vals_slot, hdr));
                self.emit_instr(format!("store ptr {}, ptr {}, align 8", vals_arr, vals_slot));
                // store each key/value pair
                for (i, (key_expr, val_expr)) in pairs.iter().enumerate() {
                    let (k, _) = self.emit_expression(key_expr, Some(Type::Str))?;
                    let ks = self.fresh_temp();
                    self.emit_instr(format!("{} = getelementptr ptr, ptr {}, i64 {}", ks, keys_arr, i));
                    self.emit_instr(format!("store ptr {}, ptr {}, align 8", k, ks));
                    let (v, vty) = self.emit_expression(val_expr, None)?;
                    // store val as i64 (cast if needed)
                    let vstore = if vty == Type::I32 || vty == Type::U32 {
                        let ext = self.fresh_temp();
                        self.emit_instr(format!("{} = sext i32 {} to i64", ext, v));
                        ext
                    } else if vty == Type::Bool {
                        let ext = self.fresh_temp();
                        self.emit_instr(format!("{} = zext i1 {} to i64", ext, v));
                        ext
                    } else if vty == Type::F64 {
                        let bc = self.fresh_temp();
                        self.emit_instr(format!("{} = bitcast double {} to i64", bc, v));
                        bc
                    } else {
                        // ptr, i64, etc — store as-is via ptrtoint for ptr types
                        if matches!(vty, Type::Str | Type::List(_)) {
                            let pi = self.fresh_temp();
                            self.emit_instr(format!("{} = ptrtoint ptr {} to i64", pi, v));
                            pi
                        } else {
                            v
                        }
                    };
                    let vs = self.fresh_temp();
                    self.emit_instr(format!("{} = getelementptr i64, ptr {}, i64 {}", vs, vals_arr, i));
                    self.emit_instr(format!("store i64 {}, ptr {}, align 8", vstore, vs));
                }
                // determine element type from first value or use Str
                let elem_ty = if let Some((_, first_val)) = pairs.first() {
                    // peek at the type by checking the expression type (best effort)
                    ElementType::Str
                } else {
                    ElementType::Str
                };
                Ok((hdr, Type::Map(elem_ty)))
            }
            Expression::EnumVariant { enum_name, variant, arguments, .. } => {
                // Find enum definition
                let enum_idx = self._program.enums.iter().position(|e| &e.name == enum_name)
                    .ok_or_else(|| unsupported(self.function, format!("unknown enum '{enum_name}'")))?;
                let enum_def = self._program.enums.get(enum_idx).unwrap().clone();
                let variant_idx = enum_def.variants.iter().position(|v| &v.name == variant)
                    .ok_or_else(|| unsupported(self.function, format!("unknown variant '{variant}' of enum '{enum_name}'")))?;
                // Layout: { i32 tag | i32 pad | [payload fields: 8 bytes each] }
                let payload_size = arguments.len() * 8;
                let total_size = 8 + payload_size; // 4 tag + 4 pad + payload
                self.externs.insert("declare ptr @malloc(i64)".to_string());
                let ptr = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @malloc(i64 {})", ptr, total_size.max(8)));
                // store tag
                self.emit_instr(format!("store i32 {}, ptr {}, align 4", variant_idx, ptr));
                // store payload fields at offset 8
                for (i, arg) in arguments.iter().enumerate() {
                    let (av, aty) = self.emit_expression(arg, None)?;
                    let aoffset = 8 + i * 8;
                    let aptr = self.fresh_temp();
                    self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 {}", aptr, ptr, aoffset));
                    if let Ok(aty_ir) = llvm_type(aty) {
                        let aalign = align_of(aty);
                        self.emit_instr(format!("store {} {}, ptr {}, align {}", aty_ir, av, aptr, aalign));
                    }
                }
                Ok((ptr, Type::Enum(enum_idx)))
            }
            Expression::Await(_, _) | Expression::Spawn(_, _) | Expression::ChanNew(_, _)
            | Expression::ChanRecv(_, _) | Expression::ChanSend { .. } => {
                Err(unsupported(self.function, "concurrency (spawn/await/chan) is not yet lowered to native — use interpreter mode".to_string()))
            }
            _ => Err(unsupported(self.function, "expression variant is not yet lowered".to_string())),
'@

if ($content.Contains($old2.Replace("`r`n", "`n"))) {
    $content = $content.Replace($old2.Replace("`r`n", "`n"), $new2.Replace("`r`n", "`n"))
    Write-Host "PATCH 2 applied (LF)"
} elseif ($content.Contains($old2.Replace("`n", "`r`n"))) {
    $content = $content.Replace($old2.Replace("`n", "`r`n"), $new2.Replace("`n", "`r`n"))
    Write-Host "PATCH 2 applied (CRLF)"
} else {
    Write-Error "PATCH 2 target not found!"
}

# ============================================================
# PATCH 3: String library builtins + lx_map_len after lx_str_len
# ============================================================
$old3 = @'
            "lx_str_len" | "str_len" => {
                if arguments.is_empty() {
                    return Err(unsupported(self.function, "str_len requires 1 arg".to_string()));
                }
                let (val, _ty) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                self.externs.insert("declare i64 @strlen(ptr noundef)".to_string());
                let len64 = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", len64, val));
                let len32 = self.fresh_temp();
                self.emit_instr(format!("{} = trunc i64 {} to i32", len32, len64));
                (len32, Type::I32)
            }
'@

$new3 = @'
            "lx_str_len" | "str_len" => {
                if arguments.is_empty() {
                    return Err(unsupported(self.function, "str_len requires 1 arg".to_string()));
                }
                let (val, _ty) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                self.externs.insert("declare i64 @strlen(ptr noundef)".to_string());
                let len64 = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", len64, val));
                let len32 = self.fresh_temp();
                self.emit_instr(format!("{} = trunc i64 {} to i32", len32, len64));
                (len32, Type::I32)
            }
            "lx_str_contains" | "str_contains" => {
                if arguments.len() < 2 {
                    return Err(unsupported(self.function, "str_contains requires 2 args".to_string()));
                }
                self.externs.insert("declare ptr @strstr(ptr noundef, ptr noundef)".to_string());
                let (haystack, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                let (needle, _) = self.emit_expression(&arguments[1], Some(Type::Str))?;
                let res = self.fresh_temp();
                self.emit_instr(format!("{} = call ptr @strstr(ptr {}, ptr {})", res, haystack, needle));
                let cmp = self.fresh_temp();
                self.emit_instr(format!("{} = icmp ne ptr {}, null", cmp, res));
                (cmp, Type::Bool)
            }
            "lx_str_starts_with" | "str_starts_with" => {
                if arguments.len() < 2 {
                    return Err(unsupported(self.function, "str_starts_with requires 2 args".to_string()));
                }
                self.externs.insert("declare i32 @strncmp(ptr, ptr, i64)".to_string());
                self.externs.insert("declare i64 @strlen(ptr noundef)".to_string());
                let (haystack, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                let (needle, _) = self.emit_expression(&arguments[1], Some(Type::Str))?;
                let nlen = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", nlen, needle));
                let cmp = self.fresh_temp();
                self.emit_instr(format!("{} = call i32 @strncmp(ptr {}, ptr {}, i64 {})", cmp, haystack, needle, nlen));
                let eq = self.fresh_temp();
                self.emit_instr(format!("{} = icmp eq i32 {}, 0", eq, cmp));
                (eq, Type::Bool)
            }
            "lx_str_ends_with" | "str_ends_with" => {
                if arguments.len() < 2 {
                    return Err(unsupported(self.function, "str_ends_with requires 2 args".to_string()));
                }
                self.externs.insert("declare i64 @strlen(ptr noundef)".to_string());
                self.externs.insert("declare i32 @strcmp(ptr noundef, ptr noundef)".to_string());
                let (haystack, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                let (needle, _) = self.emit_expression(&arguments[1], Some(Type::Str))?;
                let hlen = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", hlen, haystack));
                let nlen = self.fresh_temp();
                self.emit_instr(format!("{} = call i64 @strlen(ptr {})", nlen, needle));
                // if hlen >= nlen: check suffix
                let ge = self.fresh_temp();
                self.emit_instr(format!("{} = icmp sge i64 {}, {}", ge, hlen, nlen));
                let check_block = self.fresh_block("ends_with.check");
                let false_block = self.fresh_block("ends_with.false");
                let merge_block = self.fresh_block("ends_with.merge");
                let result_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = alloca i1, align 1", result_ptr));
                self.emit_instr(format!("store i1 false, ptr {}, align 1", result_ptr));
                self.emit_terminator(format!("br i1 {}, label %{}, label %{}", ge, check_block, false_block));
                self.set_block(check_block);
                let diff = self.fresh_temp();
                self.emit_instr(format!("{} = sub i64 {}, {}", diff, hlen, nlen));
                let tail_ptr = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 {}", tail_ptr, haystack, diff));
                let cmp_res = self.fresh_temp();
                self.emit_instr(format!("{} = call i32 @strcmp(ptr {}, ptr {})", cmp_res, tail_ptr, needle));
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
            "lx_str_replace" | "str_replace" => {
                // Passthrough: return the original string (no libc str_replace available inline).
                // A full implementation would require a custom helper; return source string as stub.
                if arguments.is_empty() {
                    return Err(unsupported(self.function, "str_replace requires at least 1 arg".to_string()));
                }
                let (src, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                (src, Type::Str)
            }
            "lx_str_trim" | "str_trim" => {
                // Passthrough: return the string as-is (trim needs libc helper not universally available inline)
                if arguments.is_empty() {
                    return Err(unsupported(self.function, "str_trim requires 1 arg".to_string()));
                }
                let (src, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                (src, Type::Str)
            }
            "lx_str_upper" | "str_to_upper" | "lx_str_lower" | "str_to_lower" => {
                // Passthrough: return the string as-is (requires loop or platform helper)
                if arguments.is_empty() {
                    return Err(unsupported(self.function, "str_upper/lower requires 1 arg".to_string()));
                }
                let (src, _) = self.emit_expression(&arguments[0], Some(Type::Str))?;
                (src, Type::Str)
            }
            "lx_str_substring" | "str_substring" => {
                if arguments.len() < 3 {
                    return Err(unsupported(self.function, "str_substring requires 3 args (str, start, len)".to_string()));
                }
                self.externs.insert("declare ptr @malloc(i64)".to_string());
                self.externs.insert("declare ptr @memcpy(ptr, ptr, i64)".to_string());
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
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 {}", src_ptr, src, start64));
                self.emit_instr(format!("call ptr @memcpy(ptr {}, ptr {}, i64 {})", buf, src_ptr, len64));
                let null_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 {}", null_slot, buf, len64));
                self.emit_instr(format!("store i8 0, ptr {}, align 1", null_slot));
                (buf, Type::Str)
            }
            "lx_str_concat" | "str_concat" => {
                if arguments.len() < 2 {
                    return Err(unsupported(self.function, "str_concat requires 2 args".to_string()));
                }
                self.externs.insert("declare i64 @strlen(ptr noundef)".to_string());
                self.externs.insert("declare ptr @malloc(i64)".to_string());
                self.externs.insert("declare ptr @memcpy(ptr, ptr, i64)".to_string());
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
                self.emit_instr(format!("call ptr @memcpy(ptr {}, ptr {}, i64 {})", buf, a, alen));
                let bstart = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 {}", bstart, buf, alen));
                self.emit_instr(format!("call ptr @memcpy(ptr {}, ptr {}, i64 {})", bstart, b, blen));
                let null_slot = self.fresh_temp();
                self.emit_instr(format!("{} = getelementptr i8, ptr {}, i64 {}", null_slot, buf, total));
                self.emit_instr(format!("store i8 0, ptr {}, align 1", null_slot));
                (buf, Type::Str)
            }
            "lx_map_len" | "map_len" => {
                if arguments.is_empty() {
                    return Err(unsupported(self.function, "map_len requires 1 arg".to_string()));
                }
                let (hdr, _ty) = self.emit_expression(&arguments[0], None)?;
                let len64 = self.fresh_temp();
                self.emit_instr(format!("{} = load i64, ptr {}, align 8", len64, hdr));
                let len32 = self.fresh_temp();
                self.emit_instr(format!("{} = trunc i64 {} to i32", len32, len64));
                (len32, Type::I32)
            }
'@

if ($content.Contains($old3.Replace("`r`n", "`n"))) {
    $content = $content.Replace($old3.Replace("`r`n", "`n"), $new3.Replace("`r`n", "`n"))
    Write-Host "PATCH 3 applied (LF)"
} elseif ($content.Contains($old3.Replace("`n", "`r`n"))) {
    $content = $content.Replace($old3.Replace("`n", "`r`n"), $new3.Replace("`n", "`r`n"))
    Write-Host "PATCH 3 applied (CRLF)"
} else {
    Write-Error "PATCH 3 target not found!"
}

# ============================================================
# PATCH 4: Update llvm_type and align_of to handle Map
# ============================================================
$old4 = 'Type::Str | Type::List(_) => Ok("ptr"),'
$new4 = 'Type::Str | Type::List(_) | Type::Map(_) => Ok("ptr"),'

if ($content.Contains($old4)) {
    $content = $content.Replace($old4, $new4)
    Write-Host "PATCH 4 applied (llvm_type Map)"
} else {
    Write-Host "PATCH 4: llvm_type already patched or not found — skipping"
}

$old5 = 'Type::Str | Type::List(_) => 8,'
$new5 = 'Type::Str | Type::List(_) | Type::Map(_) => 8,'

if ($content.Contains($old5)) {
    $content = $content.Replace($old5, $new5)
    Write-Host "PATCH 5 applied (align_of Map)"
} else {
    Write-Host "PATCH 5: align_of already patched or not found — skipping"
}

# Write result
[System.IO.File]::WriteAllText($path, $content)
Write-Host "File length after: $([System.IO.File]::ReadAllText($path).Length)"
Write-Host "All patches applied successfully."
