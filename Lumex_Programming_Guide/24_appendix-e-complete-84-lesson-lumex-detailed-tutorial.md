# Appendix E: Complete 84-Lesson Lumex Detailed Tutorial

This curriculum restores the complete 84-lesson learning path. Study the lessons in order, type every example into a .lumex source file, run the formatter and compiler, then complete the practice task before moving forward. Function declarations use the approved fn syntax throughout.

> **Compiler compatibility:** Compiler-core lessons use the canonical `Int`/`Float`/`Bool`/`String`, `List`, `Map`, `T?`, `class`, `store`, `fn`, `&&`/`||`/`!`, and `print` forms. Later lessons on `Result`/`?`, named or default arguments, record literals, tuples, inclusive ranges, indentation `match`, `if`/`match` expressions, `enum` declarations, class methods, generics, `impl`/traits, `try`/`finally`, store runtime access, `?.`, method-style helpers, mixed numeric arithmetic, non-core runtime helpers, `Set`, `range()`, `async`/`await`, `spawn`, channels, and transactions use target-profile or runtime extensions. On the current Rust core, use [DECISIONS.md §5](DECISIONS.md#5-compiler-core-compatibility-matrix): positional arguments, exclusive `..`, brace `lx_enum` plus brace `match`, `lx_list_append`/`lx_list_len`, `str_*` helpers, explicit numeric casts, and `T?`/`null`/`??` without `?.`.

## Module 1: Setup and First Programs (Lessons 1-7)

### Lesson 1: Install the Lumex Toolchain

**Learning outcomes:** Install and verify the Lumex compiler, formatter, package manager, and editor support; create a workspace; and distinguish shell failures from compiler diagnostics.

#### Prerequisites

Use a supported Windows, macOS, or Linux workstation with permission to install software and create files. Keep all course work in a dedicated folder such as lumex-learning.

#### Step-by-step tutorial

- Create the learning folder and open it in the Lumex IDE or your configured editor.

- Install the current Lumex SDK using the official installer or approved internal package. Ensure the installer adds the Lumex executable to PATH.

- Open a new terminal and run **lumex --version**. Record the compiler and SDK versions.

- Run **lumex fmt --help** and **lumex package --help** to confirm formatter and package-manager availability.

- Create **hello.lumex** and enter the program below.

```
module learning.hello
fn main() -> Void
    print("Hello, Lumex!")
    return
```

- Format the source with **lumex fmt hello.lumex**.

- Run it with **lumex run hello.lumex**. The expected output is **Hello, Lumex!**.

- Enter an invalid terminal command such as **lumexx --version**. This is a shell or command-discovery error.

- Restore the valid command, then break the indentation in the source and run it again. This is a compiler syntax error with source location information.

#### Troubleshooting

- If Lumex is not found, restart the terminal and verify PATH.

- If the editor does not recognize .lumex, enable the Lumex extension and reopen the workspace.

- If formatting changes nothing, confirm you saved the file before running the formatter.

#### Knowledge check

Explain which component reports each failure: an unknown command, incorrect indentation, and an unresolved imported module.

#### Lesson 1 Quiz and Answers

- **Question:** What must you install before running a Lumex program?  
  **Answer:** The approved Lumex toolchain, including the compiler/runtime, formatter, and package tools.

- **Question:** Which command confirms that Lumex is available?  
  **Answer:** Run **lumex --version** in a new terminal.

- **Question:** What source-file extension should a Lumex program use?  
  **Answer:** **.lumex**.

- **Question:** Is an unknown shell command the same as a Lumex compiler error?  
  **Answer:** No. The shell reports an unknown command; the Lumex compiler reports problems inside source code.

- **Question:** Practical challenge: create and run a Hello Lumex program. What proves success?  
  **Answer:** The file formats cleanly, the run command completes, and the expected greeting appears.

### Lesson 2: Understand a Lumex Project

**Learning outcomes:** Understand the standard Lumex project layout, locate the universal entry point, identify package metadata, and keep shared, frontend, backend, assets, tests, and platform code separated.

#### Step-by-step tutorial

- From the learning folder, create a project with **lumex init learning_lab**.

- Open **learning_lab** and inspect **lumex.toml**. This file defines the package, SDK constraints, targets, dependencies, and build settings.

- Open **lib/main.lumex**. Treat it as the universal entry point that delegates to the frontend application, backend service, or selected target.

- Use **lib/shared** for reusable data models, contracts, validation, and security helpers.

- Use **lib/frontend** for screens, widgets, themes, stores, and client services. Use **lib/backend** for routes, services, repositories, jobs, and server configuration.

- Store tests under **test**, application resources under **assets**, and target integration under android, ios, windows, linux, macos, harmonyos, embedded, or web.

- Run **lumex run** from the project root, then run **lumex test**. Inspect the generated build directory without editing generated files.

#### Mini example

```
learning_lab/
  lumex.toml
  lib/main.lumex
  lib/shared/
  lib/frontend/
  lib/backend/
  assets/
  test/
```

#### Common mistakes

- Running commands outside the project root.

- Placing business rules directly in screens.

- Editing generated build output instead of source files.

#### Practice task

Create a one-page project map naming each folder, its responsibility, and one example file. Confirm that **lumex run** and **lumex test** execute from the root.

#### Lesson 2 Quiz and Answers

- **Question:** What is the purpose of **lumex.toml**?  
  **Answer:** It stores project and package configuration.

- **Question:** Where should reusable shared logic normally be placed?  
  **Answer:** In the shared source area or an appropriate shared module.

- **Question:** Should generated build files be edited by hand?  
  **Answer:** No. Edit source files and regenerate the build output.

- **Question:** Why is a project structure better than putting everything in one file?  
  **Answer:** It separates responsibilities and makes code easier to find, test, and maintain.

- **Question:** Practical challenge: identify the entry point, tests, and assets in a Lumex project.  
  **Answer:** A correct response names each location from the project tree and explains its role.

### Lesson 3: Print Text and Values

**Learning outcomes:** Print text, numeric results, typed values, and interpolated strings using valid Edition 2.0 function syntax.

#### Concepts

A string literal is enclosed in quotation marks. A numeric expression is evaluated without quotation marks. Join text and values with + and str(value); the canonical profile does not use brace interpolation.

#### Step-by-step tutorial

- Create **lesson03_output.lumex**.

- Declare a typed name and two integers.

- Print a literal, an arithmetic result, and an interpolated sentence.

- Format and run the file. Predict every line before comparing it with the console.

```
module learning.output
fn main() -> Void
    let name: String = "Shahidul"
    let left: Int = 20
    let right: Int = 4
    print("Lumex output tutorial")
    print(left + right)
    print(str(name) + " calculated " + str(left + right))
    return
```

#### Expected output

```
Lumex output tutorial
24
Shahidul calculated 24
```

#### Try it

- Change the operator from + to * and predict the result.

- Add a Float value and print it in an interpolated sentence.

- Put quotation marks around **left + right** and explain why it becomes text rather than a calculation.

#### Completion check

The program must format cleanly, compile without warnings, and print the three expected categories: literal text, evaluated number, and interpolation.

#### Lesson 3 Quiz and Answers

- **Question:** What is the difference between printing text and printing an expression?  
  **Answer:** Text is written as a string literal; an expression is evaluated before its value is printed.

- **Question:** What do quotation marks identify?  
  **Answer:** A string value.

- **Question:** What is interpolation used for?  
  **Answer:** It inserts values or evaluated expressions into readable text.

- **Question:** Predict the result of printing 20 + 4.  
  **Answer:** 24.

- **Question:** Practical challenge: print a name, a calculation, and one interpolated sentence.  
  **Answer:** The program should produce three clear output lines and compile without warnings.

### Lesson 4: Comments and Readable Source

**Learning outcomes:** Write comments that explain intent, choose meaningful identifiers, and produce readable source that remains clear after comments are removed.

#### Commenting principles

- Explain business intent, constraints, units, or a non-obvious decision.

- Do not restate an obvious assignment or calculation.

- Keep comments synchronized with the code. An outdated comment is a defect.

#### Step-by-step tutorial

- Create **lesson04_readability.lumex**.

- Implement a Celsius-to-Fahrenheit conversion.

- Add one comment explaining the formula and one describing the expected input unit.

- Use names such as **celsius** and **fahrenheit**, not **x** and **y**.

- Run **lumex fmt** and confirm that the code remains within the formatter's canonical layout.

```
module learning.readability
fn toFahrenheit(celsius: Float) -> Float
    // Convert a Celsius measurement to the Fahrenheit scale.
    return (celsius * 9.0 / 5.0) + 32.0
fn main() -> Void
    // Input values in this lesson are degrees Celsius.
    let roomCelsius: Float = 25.0
    let roomFahrenheit: Float = toFahrenheit(roomCelsius)
    print(str(roomCelsius) + " C = " + str(roomFahrenheit) + " F")
    return
```

#### Review exercise

Delete any comment that only says what the next line already states. Then ask whether the remaining names and function structure explain the program without additional commentary.

#### Acceptance criteria

Keep only useful comments, use unit-bearing names where practical, and obtain the expected value of 77.0 F for 25.0 C.

#### Lesson 4 Quiz and Answers

- **Question:** What should a useful comment explain?  
  **Answer:** Intent, constraints, units, or a decision that is not obvious from the code.

- **Question:** Should a comment repeat an obvious assignment?  
  **Answer:** No.

- **Question:** Why are meaningful names important?  
  **Answer:** They make the code understandable even when comments are removed.

- **Question:** What problem does an outdated comment create?  
  **Answer:** It misleads the reader and can hide a defect.

- **Question:** Practical challenge: improve names and remove one unnecessary comment.  
  **Answer:** The revised code must remain easy to understand and produce the same result.

### Lesson 5: Statements, Expressions, and Blocks

**Learning outcomes:** Distinguish expressions from statements, understand indentation-delimited blocks, and calculate a value once for safe reuse.

#### Core distinction

An expression produces a value, such as **unitPrice * quantity**. A statement performs an action, such as declaring a binding, calling **print**, or returning from a function. A block groups statements by indentation and uses 4-space canonical indentation.

#### Step-by-step tutorial

- Create **lesson05_blocks.lumex**.

- Declare typed inputs for unit price and quantity.

- Assign the multiplication expression to **subtotal** once.

- Reuse the stored value in two outputs instead of recalculating it.

- Add an **if** block that reports whether a discount threshold is reached.

```
module learning.blocks
fn main() -> Void
    let unitPrice: Float = 12.5
    let quantity: Int = 4
    let subtotal: Float = unitPrice * quantity
    print("Subtotal: " + str(subtotal))
    print("Recorded amount: " + str(subtotal))
    if subtotal >= 50.0
        print("Discount threshold reached")
    else
        print("Below discount threshold")
    return
```

#### Trace the program

The multiplication expression produces 50.0. The declaration statement binds that result to subtotal. The conditional expression produces a Bool used by the if statement to select one block.

#### Practice task

Change quantity to 3, predict the branch, then add a tax expression while still calculating each derived value only once.

#### Lesson 5 Quiz and Answers

- **Question:** What does an expression produce?  
  **Answer:** A value.

- **Question:** What does a statement do?  
  **Answer:** It performs an action such as declaring, printing, assigning, or returning.

- **Question:** What groups statements into one unit?  
  **Answer:** An indented block.

- **Question:** Why calculate a derived value once and reuse it?  
  **Answer:** It avoids duplicated logic and inconsistent results.

- **Question:** Practical challenge: calculate a subtotal once and use it twice.  
  **Answer:** Both outputs should use the same stored subtotal value.

### Lesson 6: Use lumex fmt and Diagnostics

**Learning outcomes:** Use the formatter and checker as a repeatable feedback loop; interpret file, line, and column information; and repair syntax errors systematically.

#### Diagnostic workflow

- Start from a working file and save a clean copy.

- Run **lumex fmt lesson06_diagnostics.lumex**.

- Run the project's check or compile command.

- Read the first diagnostic completely: severity, file, line, column, message, and suggested fix.

- Correct the earliest root error, save, and rerun. Later messages may be consequences of the first error.

- When the check passes, run the program and then the tests.

#### Controlled error lab

Introduce these errors one at a time: misspell **String**, remove a quotation mark, remove a closing parenthesis, break a required indentation level, and reference an undeclared name. Record the first diagnostic for each case.

```
module learning.diagnostics
fn greet(name: String) -> String
    return "Hello, " + str(name)
fn main() -> Void
    let message: String = greet("Lumex learner")
    print(message)
    return
```

#### How to classify messages

- **Syntax:** the parser cannot build a valid structure.

- **Name or import:** an identifier or module cannot be resolved.

- **Type:** a value does not match the declared or expected type.

- **Warning:** code may compile but contains a quality or correctness concern.

#### Completion check

Restore the file, format it, compile without warnings, and explain why fixing the first reported error often removes several later diagnostics.

#### Lesson 6 Quiz and Answers

- **Question:** What does **lumex fmt** do?  
  **Answer:** It applies the standard Lumex source formatting.

- **Question:** Which diagnostic should normally be fixed first?  
  **Answer:** The earliest root error.

- **Question:** Why can one indentation mistake create many messages?  
  **Answer:** It changes how the parser understands the remaining code.

- **Question:** Name two parts of a useful diagnostic.  
  **Answer:** File, line, column, severity, message, or suggested correction.

- **Question:** Practical challenge: introduce and repair one syntax error.  
  **Answer:** Use the reported location, fix the root cause, then rerun the formatter and checker.

### Lesson 7: Module 1 Project

**Project objective:** Combine workspace setup, typed values, expressions, functions, comments, output, formatting, and diagnostic correction in one complete personal-profile program.

#### Project specification

- Create **module01_profile.lumex**.

- Store a name, professional role, learning goal, completed lesson count, and total lesson count using explicit types.

- Write at least one typed function and call it from **main**.

- Calculate a progress percentage once and reuse it.

- Add only comments that explain intent or a non-obvious rule.

#### Reference implementation

```
module learning.profile
fn progressPercent(completed: Int, total: Int) -> Float
    return completed * 100.0 / total
fn main() -> Void
    let name: String = "Md. Shahidul Islam"
    let role: String = "Quality Assurance Leader"
    let goal: String = "Build reliable Lumex applications"
    let completed: Int = 7
    let total: Int = 84
    let progress: Float = progressPercent(completed, total)
    // Keep the learning summary readable in a terminal.
    print("Name: " + str(name))
    print("Role: " + str(role))
    print("Learning goal: " + str(goal))
    print("Progress: " + str(completed) + "/" + str(total) + " (" + str(progress) + "%)")
    return
```

#### Verification procedure

- Predict the output and run the program.

- Run **lumex fmt** and confirm canonical 4-space indentation.

- Run the checker or compiler and resolve every warning.

- Change completed from 7 to 14 and verify the percentage updates without changing the print logic.

- Introduce one controlled syntax error, use the diagnostic location to repair it, and rerun.

#### Deliverables and rubric

Submit the formatted .lumex source and a short text record of the commands used. Score the project on correctness (40%), approved syntax and types (20%), readability (15%), diagnostic-free build (15%), and successful modification test (10%). The project is complete only when it runs, formats, and compiles without warnings.

#### Lesson 7 Quiz and Answers

- **Question:** Which Module 1 skills must the project combine?  
  **Answer:** Setup, values, expressions, functions, comments, output, formatting, and diagnostic correction.

- **Question:** Why should progress be calculated in a function?  
  **Answer:** The rule becomes reusable and testable.

- **Question:** What must happen before the project is complete?  
  **Answer:** It must run, format, and compile without warnings.

- **Question:** If completed lessons double, what should change automatically?  
  **Answer:** The calculated progress percentage.

- **Question:** Practical challenge: personalize the project and verify its output.  
  **Answer:** Replace the sample values, predict the output, run it, and confirm every line.

## Module 2: Values and Types (Lessons 8-14)

### Lesson 8: Immutable Bindings with let

**Learning objective:** Bind values that must not change after initialization and recognize compiler protection against reassignment.

**Concept:** Use **let** for ordinary local data. An immutable binding makes intent explicit: the name always refers to the value assigned when it was declared. Prefer **let** unless the algorithm genuinely requires updates.

```
fn main()
    let product_name: String = "Oral Saline"
    let unit_price: Float = 12.50
    let quantity: Int = 4
    let subtotal = unit_price * quantity.to_float()
    print("Product: " + str(product_name))
    print("Subtotal: " + str(subtotal))
```

**Walkthrough:** **product_name**, **unit_price**, and **quantity** are created once. **subtotal** is inferred from the multiplication result. Converting quantity to a floating-point value prevents an incompatible numeric operation.

**Compiler check:** Add unit_price = 15.00 after the declaration. Compilation should fail because a **let** binding cannot be reassigned. Restore the valid program after observing the diagnostic.

**Common mistakes:** Using **var** by habit, confusing immutable binding with immutable object contents, or mixing integer and floating-point values without conversion.

**Try it:** Add a discount amount as another immutable value and print the final amount. Then explain which names represent inputs and which name represents a derived value.

**Completion check:** The file formats cleanly, runs, prints the expected values, and the deliberate reassignment produces a clear diagnostic.

#### Lesson 8 Quiz and Answers

- **Question:** What does **let** create?  
  **Answer:** An immutable binding.

- **Question:** Can a let binding be reassigned?  
  **Answer:** No.

- **Question:** Why prefer let by default?  
  **Answer:** It prevents accidental changes and makes intent clear.

- **Question:** Is a derived subtotal suitable for let?  
  **Answer:** Yes, when it is calculated once.

- **Question:** Practical challenge: attempt reassignment and explain the diagnostic.  
  **Answer:** The compiler should reject changing the immutable binding.

### Lesson 9: Mutable State with var

**Learning objective:** Use **var** for intentionally changing state and make every update easy to trace.

**Concept:** A mutable binding may be assigned a new value after initialization. Mutation is useful for counters, accumulators, and loop state, but unnecessary mutation makes programs harder to reason about.

```
fn main()
    var score: Int = 0
    print("Initial score: " + str(score))
    score = score + 10
    print("After round 1: " + str(score))
    score = score + 15
    print("After round 2: " + str(score))
    score = score - 5
    print("Final score: " + str(score))
```

**Walkthrough:** The score begins at zero and changes three times. Printing after each assignment creates a simple state trace and makes an incorrect update visible.

**Decision rule:** Choose **var** only when the same name must represent successive values. Keep fixed inputs, labels, rates, and identifiers as **let** or **const**.

**Common mistakes:** Forgetting **var** before reassignment, updating the wrong variable, or hiding several unrelated changes in one expression.

**Try it:** Add a fourth round, prevent the final score from dropping below zero, and print a message after each change.

**Completion check:** Predict each intermediate score before running and confirm the printed trace matches the prediction.

#### Lesson 9 Quiz and Answers

- **Question:** What does **var** represent?  
  **Answer:** A mutable binding whose value may change.

- **Question:** Give one good use of var.  
  **Answer:** A counter, accumulator, or changing loop state.

- **Question:** Should a fixed tax rate use var?  
  **Answer:** No; use a constant or immutable binding.

- **Question:** Why print a value after each update during learning?  
  **Answer:** It creates a trace that reveals incorrect changes.

- **Question:** Practical challenge: update a score three times.  
  **Answer:** Predict and verify every intermediate and final score.

### Lesson 10: Constants with const

**Learning objective:** Define named compile-time constants for values that are fixed across the program.

**Concept:** Use **const** for stable configuration or domain values known at compile time. Give constants descriptive uppercase names so they are easy to distinguish from runtime bindings.

```
const TAX_RATE: Float = 0.15
const MAX_RETRIES: Int = 3
fn main()
    let subtotal: Float = 200.00
    let tax = subtotal * TAX_RATE
    let total = subtotal + tax
    print("Tax: " + str(tax))
    print("Total: " + str(total))
    print("Maximum retries: " + str(MAX_RETRIES))
```

**Walkthrough:** The tax rate and retry limit are declared once and reused by name. This avoids unexplained literals and ensures one controlled value is used everywhere.

**When not to use const:** Values read from users, files, environment settings, databases, or calculations belong in runtime bindings.

**Common mistakes:** Repeating 0.15 in multiple calculations, attempting to assign a runtime result to a constant, or changing the constant later.

**Try it:** Add **DISCOUNT_RATE**, calculate a discounted subtotal, and verify that each rate appears only once in the source.

**Completion check:** The program contains no duplicate tax or retry literals and compiles with explicit constant types.

#### Lesson 10 Quiz and Answers

- **Question:** What keyword defines a compile-time constant?  
  **Answer:** **const**.

- **Question:** Why name constants instead of repeating literals?  
  **Answer:** One controlled value is easier to understand and update.

- **Question:** Is user input normally a const?  
  **Answer:** No, because it is known only at runtime.

- **Question:** Give one suitable constant.  
  **Answer:** TAX_RATE, MAX_RETRIES, or another fixed configuration value.

- **Question:** Practical challenge: add a named discount rate.  
  **Answer:** Declare it once and use its name in the calculation.

### Lesson 11: Integer and Floating-Point Numbers

**Learning objective:** Select appropriate numeric types, understand integer division, and convert deliberately when precision is required.

**Concept:** Integers represent whole numbers. Floating-point values represent fractional quantities. Operations normally require compatible types, and integer division may discard the fractional remainder.

```
fn main()
    let total_marks: Int = 275
    let subject_count: Int = 4
    let integer_average = total_marks / subject_count
    let precise_average = total_marks.to_float() / subject_count.to_float()
    print("Integer average: " + str(integer_average))
    print("Precise average: " + str(precise_average))
```

**Walkthrough:** Integer-only division produces a whole-number result. Explicit conversion before division preserves the fractional part. Convert before the operation, not after information has already been lost.

**Precision note:** Floating-point values are convenient for measurement and general calculation but may not represent every decimal exactly. Use the language's approved decimal or fixed-point facility for money when exact decimal arithmetic is required.

**Common mistakes:** Assuming integer division returns a fraction, converting only the final integer result, and mixing types without an explicit conversion.

**Try it:** Calculate the average of three temperatures, then test values that divide evenly and values that leave a remainder.

**Completion check:** Explain why the two printed averages differ and identify which result is appropriate for the stated requirement.

#### Lesson 11 Quiz and Answers

- **Question:** What does Int represent?  
  **Answer:** Whole numbers.

- **Question:** What does Float represent?  
  **Answer:** Numbers that may have a fractional part.

- **Question:** What can integer division lose?  
  **Answer:** The fractional remainder.

- **Question:** When should conversion occur for a precise average?  
  **Answer:** Before division.

- **Question:** Practical challenge: compare integer and floating averages.  
  **Answer:** Run both calculations and explain why the results differ.

### Lesson 12: Boolean and Text Types

**Learning objective:** Create Boolean and text values, derive conditions, and produce readable output through interpolation.

**Concept:** A Boolean stores **true** or **false**. Text values store human-readable content. Comparisons produce Booleans that can be printed directly or used in control flow.

```
fn main()
    let name: String = "Amina"
    let age: Int = 21
    let is_adult: Bool = age >= 18
    let status: String = "registered"
    print(str(name) + " is " + str(age) + " years old.")
    print("Adult: " + str(is_adult) + "; status: " + str(status))
```

**Walkthrough:** The expression age >= 18 evaluates to a Boolean. Interpolation inserts named values into a string without manual concatenation.

**Text choices:** Use a string for words or sentences. If Lumex distinguishes a single-character type, use it only when the program truly needs one character rather than general text.

**Common mistakes:** Placing quotes around **true**, treating text as a Boolean, comparing numbers stored as strings, or producing unclear output labels.

**Try it:** Add **has_id**, calculate **can_enter** from both age and identification status, and print a complete sentence.

**Completion check:** Test at ages 17 and 18 and confirm the boundary condition behaves as intended.

#### Lesson 12 Quiz and Answers

- **Question:** Which two values can Bool store?  
  **Answer:** true and false.

- **Question:** What type stores text?  
  **Answer:** String.

- **Question:** What type results from age >= 18?  
  **Answer:** Bool.

- **Question:** Should true be written in quotation marks when it is Boolean?  
  **Answer:** No.

- **Question:** Practical challenge: derive and print an eligibility flag.  
  **Answer:** Use a comparison and confirm the boundary case behaves correctly.

### Lesson 13: Type Inference and Annotation

**Learning objective:** Let Lumex infer obvious local types while using explicit annotations at important interfaces and ambiguous expressions.

**Concept:** Type inference reduces repetition when the initializer communicates the type clearly. An annotation documents the contract and lets the compiler detect mismatches at the declaration or function boundary.

```
fn calculate_total(price: Float, quantity: Int) -> Float
    return price * quantity.to_float()
fn main()
    let product = "ORS Sachet"
    let quantity = 5
    let unit_price: Float = 10.50
    let total: Float = calculate_total(unit_price, quantity)
    print(str(product) + ": " + str(quantity) + " units, total " + str(total))
```

**Walkthrough:** Local values **product** and **quantity** are inferred. Function parameters and the return value are annotated because they form a reusable API contract. The explicit type on **total** documents the expected result.

**Diagnostic exercise:** Change **unit_price** to a quoted value such as "10.50". Read the mismatch diagnostic, identify expected and actual types, then restore the valid declaration.

**Common mistakes:** Over-annotating every obvious local, leaving public function contracts unclear, or using annotations to force incompatible data rather than correcting it.

**Try it:** Add a typed discount function and call it from **main**. Keep simple intermediate values inferred.

**Completion check:** State why each annotation is useful and confirm an intentional mismatch is caught before execution.

#### Lesson 13 Quiz and Answers

- **Question:** What is type inference?  
  **Answer:** The compiler determines a value's type from its initializer.

- **Question:** Where are explicit types especially useful?  
  **Answer:** Function parameters, return values, public APIs, and ambiguous expressions.

- **Question:** Should an annotation be used to hide incompatible data?  
  **Answer:** No; correct or convert the data.

- **Question:** Why keep obvious local types inferred?  
  **Answer:** It reduces repetition while retaining safety.

- **Question:** Practical challenge: create one inferred and one annotated value.  
  **Answer:** Explain why each choice is suitable.

### Lesson 14: Module 2 Project

**Project objective:** Combine immutable bindings, controlled mutation, constants, numeric conversion, type annotations, Booleans, and text interpolation in one invoice program.

**Requirements:**

- Use an immutable invoice identifier and product name.

- Use a mutable quantity and demonstrate one justified update.

- Define the tax rate as a named constant.

- Use explicit numeric types at the calculation boundary.

- Print quantity, subtotal, tax, total, and a Boolean review flag.

```
const TAX_RATE: Float = 0.15
fn invoice_total(unit_price: Float, quantity: Int) -> Float
    let subtotal = unit_price * quantity.to_float()
    return subtotal + (subtotal * TAX_RATE)
fn main()
    let invoice_id: String = "INV-2026-001"
    let product_name: String = "ORS Sachet"
    let unit_price: Float = 12.50
    var quantity: Int = 10
    quantity = quantity + 2
    let subtotal = unit_price * quantity.to_float()
    let tax = subtotal * TAX_RATE
    let total = invoice_total(unit_price, quantity)
    let requires_review: Bool = total >= 150.00
    print("Invoice: " + str(invoice_id))
    print("Product: " + str(product_name))
    print("Quantity: " + str(quantity))
    print("Subtotal: " + str(subtotal))
    print("Tax: " + str(tax))
    print("Total: " + str(total))
    print("Requires review: " + str(requires_review))
```

**Build sequence:** First declare fixed data, then update quantity, calculate subtotal and tax, call the typed function, derive the review flag, and finally print a readable invoice summary.

**Verification:** Calculate the expected result manually. With quantity 12 and unit price 12.50, subtotal is 150.00, tax is 22.50, and total is 172.50. Confirm the program prints the same results.

**Extension tasks:** Add a discount constant, reject zero quantity, and extract the review test into a typed function.

**Acceptance criteria:** The project uses approved **fn** syntax, contains no unexplained duplicate literals, formats cleanly, compiles without warnings, prints all required fields, and includes at least three test cases: normal quantity, boundary total, and invalid quantity.

#### Lesson 14 Quiz and Answers

- **Question:** Which binding should store an invoice ID?  
  **Answer:** An immutable binding.

- **Question:** Which keyword suits a quantity that changes?  
  **Answer:** var.

- **Question:** Which keyword suits a fixed tax rate?  
  **Answer:** const.

- **Question:** What should the invoice print?  
  **Answer:** Quantity, subtotal, tax, total, and the required status or review flag.

- **Question:** Practical challenge: verify one boundary total.  
  **Answer:** Calculate it manually, run the program, and compare the values.

## Module 3: Operators and Decisions (Lessons 15-21)

### Lesson 15: Arithmetic Operators

**Learning objective:** Apply addition, subtraction, multiplication, division, remainder, and precedence correctly, and choose numeric types that prevent unintended truncation.

**Core operators:** **+** adds, **-** subtracts, * multiplies, **/** divides, and **%** returns the remainder. Operators of equal precedence are evaluated from left to right. Multiplication, division, and remainder are evaluated before addition and subtraction; parentheses override the default order.

**Worked example:**

```
fn main()
    let total_sachets: Int = 1250
    let sachets_per_carton: Int = 48
    let complete_cartons: Int = total_sachets / sachets_per_carton
    let remaining_sachets: Int = total_sachets % sachets_per_carton
    let packed_sachets: Int = complete_cartons * sachets_per_carton
    print("Complete cartons: " + str(complete_cartons))
    print("Remaining sachets: " + str(remaining_sachets))
    print("Check: " + str(packed_sachets + remaining_sachets))
```

**Expected result:** 26 complete cartons and 2 remaining sachets. The final check reconstructs 1,250 sachets.

**Precedence example:** 10 + 2 * 3 evaluates to 16, while (10 + 2) * 3 evaluates to 36.

**Important:** Integer division discards the fractional portion. Use Float operands when a decimal result is required, for example 1250.0 / 48.0.

**Try it:** Change the total to 2,417 sachets and the carton size to 60. Predict the quotient and remainder before running the program.

**Completion check:** Explain why division and remainder together are useful for packaging calculations, and verify that complete_cartons * sachets_per_carton + remaining_sachets == total_sachets.

#### Lesson 15 Quiz and Answers

- **Q:** Name five arithmetic operators.  
  **A:** +, -, *, /, and %.

- **Q:** What does % return?  
  **A:** The remainder.

- **Q:** Which is evaluated first: addition or multiplication?  
  **A:** Multiplication.

- **Q:** How can you change the default order?  
  **A:** Use parentheses.

- **Q:** Find complete cartons and remainder for a quantity.  
  **A:** Use integer division for cartons and % for the remainder.

### Lesson 16: Comparison Operators

**Learning objective:** Compare numeric and text values using equality and ordering operators, and distinguish comparison from assignment or binding.

**Comparison operators:** **==** means equal to, **!=** means not equal to, **<** means less than, **<=** means less than or equal to, **>** means greater than, and **>=** means greater than or equal to. Every comparison produces a Bool value.

**Worked example:**

```
fn main()
    let result: Float = 98.7
    let lower_limit: Float = 95.0
    let upper_limit: Float = 105.0
    let meets_lower: Bool = result >= lower_limit
    let meets_upper: Bool = result <= upper_limit
    let exactly_target: Bool = result == 100.0
    print("Meets lower limit: " + str(meets_lower))
    print("Meets upper limit: " + str(meets_upper))
    print("Exactly target: " + str(exactly_target))
```

**Boundary behavior:** A result equal to a specification limit passes that boundary only when the rule uses >= or <=. Using > or < would incorrectly exclude the limit itself.

**Text comparison:** status == "Approved" checks exact equality. Case and spacing differences may make two values unequal, so normalize external input when the application requires case-insensitive behavior.

**Common mistake:** Do not confuse creating or updating a value with asking whether two values are equal. A binding statement stores a value; == asks a question and returns true or false.

**Try it:** Test 94.9, 95.0, 100.0, 105.0, and 105.1 against the limits. Record the expected Boolean results before execution.

**Completion check:** Confirm that both exact boundaries are accepted and values immediately outside the boundaries are rejected.

#### Lesson 16 Quiz and Answers

- **Q:** What type does a comparison return?  
  **A:** Bool.

- **Q:** What means equal to?  
  **A:** ==.

- **Q:** What means not equal?  
  **A:** !=.

- **Q:** Why use >= at an inclusive lower limit?  
  **A:** It accepts the limit itself.

- **Q:** Test values at, below, and above a limit.  
  **A:** Confirm the Boolean result for each boundary.

### Lesson 17: Logical Operators

**Learning objective:** Combine Boolean conditions with `&&`, `||`, and `!`, using parentheses to make business rules explicit.

**Operator meaning:** `&&` is true only when both operands are true. `||` is true when at least one operand is true. `!` reverses a Boolean value.

**Worked example:**

```
fn main()
    let identity_passed: Bool = true
    let assay: Float = 99.2
    let lower_limit: Float = 95.0
    let upper_limit: Float = 105.0
    let assay_in_range: Bool = assay >= lower_limit && assay <= upper_limit
    let batch_acceptable: Bool = identity_passed && assay_in_range
    let requires_investigation: Bool = !batch_acceptable
    print("Batch acceptable: " + str(batch_acceptable))
    print("Investigation required: " + str(requires_investigation))
```

**Grouping:** Parentheses should be used when a condition mixes `&&` and `||`. For example, `identity_passed && (assay_in_range || approved_exception)` states the intended rule clearly.

**Short-circuit behavior:** In many conditions, evaluation can stop as soon as the final result is known. In an and expression, a false left side makes the whole expression false. In an or expression, a true left side makes the whole expression true. Do not rely on the right side for essential side effects.

**Try it:** Test all four combinations of identity pass/fail and assay in-range/out-of-range. Add an approved_exception flag and write the rule so that identity must always pass.

**Completion check:** Create a truth table and confirm the program matches every row.

#### Lesson 17 Quiz and Answers

- **Q:** When is A and B true?  
  **A:** Only when both are true.

- **Q:** When is A or B true?  
  **A:** When at least one is true.

- **Q:** What does not do?  
  **A:** Reverses a Boolean.

- **Q:** Why add parentheses?  
  **A:** To make mixed logic unambiguous.

- **Q:** Build a pass rule from two checks.  
  **A:** Combine both required checks with and.

### Lesson 18: if and else

**Learning objective:** Use if and else to select exactly one of two paths while keeping the condition readable and each branch focused.

**Basic form:** The condition must evaluate to Bool. When it is true, the if block runs; otherwise, the else block runs.

**Worked example:**

```
fn main()
    let score: Int = 68
    if score >= 60
        print("Pass")
    else
        print("Try again")
```

**Boundary analysis:** A score of 60 prints Pass because the comparison includes equality. A score of 59 prints Try again.

**Good branch design:** Calculate a descriptive Boolean first when the decision is complex, such as let passed: Bool = score >= 60. This separates the business rule from the output action.

**Common mistakes:** Avoid repeating the same calculation in both branches, using deeply nested decisions when an else-if chain is clearer, or testing a non-Boolean value as though it were a condition.

**Try it:** Add validation so scores below 0 or above 100 print Invalid score. Then test -1, 0, 59, 60, 100, and 101.

**Completion check:** For every test value, identify which branch should run before executing the program.

#### Lesson 18 Quiz and Answers

- **Q:** What must an if condition produce?  
  **A:** Bool.

- **Q:** When does else run?  
  **A:** When the if condition is false.

- **Q:** What happens at score 60 with score >= 60?  
  **A:** The pass branch runs.

- **Q:** Should the same calculation be repeated in both branches?  
  **A:** No.

- **Q:** Add invalid-score handling.  
  **A:** Check below 0 or above 100 before pass/fail.

### Lesson 19: else-if Chains

**Learning objective:** Build an else-if chain for mutually exclusive categories and order conditions so the first true branch is the correct one.

**Rule:** Conditions are evaluated from top to bottom. Once a condition is true, its branch runs and the remaining branches are skipped. Therefore, grade thresholds should be ordered from highest to lowest.

**Worked example:**

```
fn grade(score: Int) -> String
    if score < 0 || score > 100
        return "Invalid"
    else if score >= 90
        return "A"
    else if score >= 80
        return "B"
    else if score >= 70
        return "C"
    else if score >= 60
        return "D"
    else
        return "F"
```
  
```
fn main()
    print(grade(84))
```

**Why order matters:** If score >= 60 appears before score >= 90, a score of 95 would be classified as D because the first true branch wins.

**Boundary test set:** Use -1, 0, 59, 60, 69, 70, 79, 80, 89, 90, 100, and 101. This set checks invalid inputs, each threshold, and the values immediately below thresholds.

**Try it:** Add plus/minus grades or convert assay results into Fail-low, Pass, and Fail-high.

**Completion check:** Confirm that each input reaches exactly one category and no valid score falls through incorrectly.

#### Lesson 19 Quiz and Answers

- **Q:** How is an else-if chain evaluated?  
  **A:** Top to bottom.

- **Q:** Why place the highest grade first?  
  **A:** The first true branch wins.

- **Q:** Which grade should 90 receive in the sample scale?  
  **A:** A.

- **Q:** What should happen for 101?  
  **A:** Return Invalid.

- **Q:** Test every cutoff.  
  **A:** Include the cutoff and the value immediately below it.

### Lesson 20: match Expressions

**Learning objective:** Use a match expression for discrete alternatives, cover every expected case, and provide a safe fallback for unexpected values.

**When to use match:** Choose match when one value is compared against a fixed set of distinct cases. Use an if/else-if chain when decisions depend mainly on ranges or unrelated Boolean expressions.

**Worked example:**

```
fn weekday_name(day: Int) -> String
    return match day
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        7 => "Sunday",
        _ => "Invalid day"
```
  
```
fn main()
    print(weekday_name(6))
```

**Exhaustiveness:** The underscore case acts as a fallback for any value not handled by earlier arms. For a closed type whose every possible value is listed, a fallback may be unnecessary; for user-supplied integers, a fallback is essential.

**Ordering:** Place specific cases before a general fallback. Each arm should return a compatible type so the complete match expression has one predictable result type.

**Try it:** Replace weekday numbers with discrete sample-status codes such as 0 = Pending, 1 = Approved, 2 = Rejected, and any other value = Invalid status.

**Completion check:** Test all seven valid weekdays plus 0 and 8, and verify that no input is left without a result.

#### Lesson 20 Quiz and Answers

- **Q:** When is match useful?  
  **A:** For a fixed set of discrete alternatives.

- **Q:** What does the fallback arm handle?  
  **A:** Unmatched values.

- **Q:** Should all arms return compatible types?  
  **A:** Yes.

- **Q:** What should weekday 8 return?  
  **A:** Invalid day.

- **Q:** Map four status codes.  
  **A:** Provide one case per code plus a safe fallback.

### Lesson 21: Module 3 Project

**Project objective:** Build a complete specification decision tool that validates inputs, performs arithmetic, applies comparisons and logical operators, uses if/else-if for ranges, and uses match for discrete result labels.

**Scenario:** A laboratory result is evaluated against an inclusive lower and upper specification limit. The program must reject impossible limits or non-finite business inputs before classifying the result.

**Requirements:**

- Accept a sample ID, result, lower limit, and upper limit.

- Reject an empty sample ID and reject a lower limit greater than the upper limit.

- Calculate the specification midpoint and the result's signed deviation from that midpoint.

- Return one status code: 0 for Pass, 1 for Fail-low, 2 for Fail-high, and 3 for Invalid input.

- Use match to convert the status code into readable text.

- Print the sample ID, limits, midpoint, result, deviation, and final status.

**Reference implementation:**

```
fn classify_result(result: Float, lower: Float, upper: Float) -> Int
    if lower > upper
        return 3
    else if Result< lower
        return 1
    else if result > upper
        return 2
    else
        return 0
```
  
```
fn status_text(code: Int) -> String
    return match code
        0 => "Pass",
        1 => "Fail-low",
        2 => "Fail-high",
        _ => "Invalid input"
```
  
```
fn main()
    let sample_id: String = "ORS-2026-001"
    let result: Float = 99.4
    let lower: Float = 95.0
    let upper: Float = 105.0
    let id_valid: Bool = sample_id != ""
    let limits_valid: Bool = lower <= upper
    let input_valid: Bool = id_valid && limits_valid
    let code: Int = if input_valid
        classify_result(result, lower, upper)
    else
        3
    let midpoint: Float = (lower + upper) / 2.0
    let deviation: Float = result - midpoint
    print("Sample: " + str(sample_id))
    print("Limits: " + str(lower) + " to " + str(upper))
    print("Midpoint: " + str(midpoint))
    print("Result: " + str(result))
    print("Deviation: " + str(deviation))
    print("Status: " + str(status_text(code)))
```

**Test matrix:**

| Case | Input | Expected status |
| --- | --- | --- |
| Inside range | 99.4, limits 95.0-105.0 | Pass |
| Exact lower boundary | 95.0, limits 95.0-105.0 | Pass |
| Exact upper boundary | 105.0, limits 95.0-105.0 | Pass |
| Below range | 94.9, limits 95.0-105.0 | Fail-low |
| Above range | 105.1, limits 95.0-105.0 | Fail-high |
| Reversed limits | 99.4, limits 105.0-95.0 | Invalid input |
| Missing ID | Empty sample ID | Invalid input |

**Build sequence:** First implement and test the classifier. Then implement the status-text match. Next add input validation. Finally calculate the midpoint and deviation and print the report.

**Acceptance criteria:** The program uses approved fn syntax, treats limits as inclusive, rejects invalid inputs, produces the expected status for every test case, and avoids duplicated classification rules.

**Extension challenge:** Add a warning band within 2% of either limit without changing the existing Pass/Fail classification.

#### Lesson 21 Quiz and Answers

- **Q:** What statuses must the tool produce?  
  **A:** Pass, Fail-low, Fail-high, and Invalid input.

- **Q:** Are limits inclusive?  
  **A:** Yes.

- **Q:** What makes limits invalid?  
  **A:** Lower limit greater than upper limit.

- **Q:** Why calculate midpoint once?  
  **A:** To avoid duplicated logic.

- **Q:** Run the full test matrix.  
  **A:** All boundary, outside-range, and invalid cases must match expected statuses.

## Module 4: Repetition and Iteration (Lessons 22-28)

### Lesson 22: Range-Based for Loops

**Learning objective:** Use range-based for loops when the number of repetitions is known, and choose inclusive or exclusive boundaries correctly.

**Core syntax:**

```
for variable in start..end
    // repeated statements
```

**Boundary rule:** start..end excludes the end value, while start..=end includes it. Use the inclusive form when the final value must be processed.

> **Current-core note:** The Rust core accepts only the exclusive form `start..end`. On the current SDK, write `for run in 1..11` to process 1 through 10. The inclusive `..=` form is a target-profile extension; see [DECISIONS.md §5](DECISIONS.md#5-compiler-core-compatibility-matrix).

**Worked example:**

```
var total: Int = 0
for run in 1..=10
    print("Run " + str(run))
    total = total + run
print("Total = " + str(total))
```

**Trace:** The loop variable takes the values 1 through 10. The accumulator begins at 0 and finishes at 55.

**Common mistakes:** Using 1..10 when 10 must be included; modifying the loop variable; or using a range when the stopping point depends on changing runtime data.

**Practice:** Print the numbers 5 through 15, then calculate the sum of only the even numbers.

**Check your understanding:** How many iterations are produced by 0..5 and by 0..=5?

#### Lesson 22 Quiz and Answers

- **Q:** What loop suits a known repetition count?  
  **A:** A range-based for loop.

- **Q:** Does start..end include end?  
  **A:** No.

- **Q:** How do you include end?  
  **A:** Use the inclusive range form.

- **Q:** What is the sum 1 through 10?  
  **A:** 55.

- **Q:** Print even values 2 through 20.  
  **A:** Use a range and select values divisible by 2.

### Lesson 23: Iterate over Collections

**Learning objective:** Iterate directly over collection elements without manually managing indexes.

**Core syntax:**

```
for item in collection
    // use item
```

**Worked example:**

```
let ingredients = ["Dextrose", "Sodium chloride", "Potassium chloride"]
var processed: Int = 0
for ingredient in ingredients
    print(ingredient)
    processed = processed + 1
print("Processed = " + str(processed))
```

**How it works:** On each iteration, ingredient refers to the next value. The loop ends automatically after the final element.

**Direct iteration versus indexing:** Prefer direct iteration when only the values are needed. Use indexes only when position matters or when coordinating multiple collections.

**Safety note:** Do not add or remove elements from the same collection while iterating unless the collection type explicitly supports that operation.

**Practice:** Store five equipment names in a list, print each name, and report how many names were processed.

**Extension:** Count how many names begin with a selected letter.

#### Lesson 23 Quiz and Answers

- **Q:** Why iterate directly over a collection?  
  **A:** It avoids unnecessary index management.

- **Q:** When is an index useful?  
  **A:** When position matters.

- **Q:** When does the loop stop?  
  **A:** After the final element.

- **Q:** Should the collection be structurally changed during ordinary iteration?  
  **A:** No, unless explicitly supported.

- **Q:** Count five names.  
  **A:** Iterate once per name and increment the count after processing.

### Lesson 24: while Loops

**Learning objective:** Use a while loop when repetition depends on a condition that changes during execution.

**Core syntax:**

```
while condition
    // repeated statements
    // update data used by condition
```

**Worked example:**

```
var count: Int = 5
while count > 0
    print(count)
    count = count - 1
print("Start")
```

**Execution model:** The condition is checked before every iteration. If it is false initially, the loop body runs zero times.

**Termination discipline:** Identify the control variable, its target, and the update that moves it toward the target. Here, count decreases until count > 0 becomes false.

**Infinite-loop warning:** Omitting count = count - 1; leaves the condition permanently true. During development, add a maximum-iteration guard when reading uncertain external input.

**Practice:** Build a countdown from 10 to 1, then rewrite it to count upward from 1 to 10.

**Debugging checklist:** Confirm initialization, condition, update direction, and boundary behavior.

#### Lesson 24 Quiz and Answers

- **Q:** When is while appropriate?  
  **A:** When repetition depends on a changing condition.

- **Q:** When is the condition checked?  
  **A:** Before each iteration.

- **Q:** What causes an infinite countdown loop?  
  **A:** Failing to decrease the counter.

- **Q:** Can a while loop run zero times?  
  **A:** Yes.

- **Q:** Create a countdown.  
  **A:** Initialize, test, print, and move the value toward termination.

### Lesson 25: break and continue

**Learning objective:** Use continue to skip the current iteration and break to exit the nearest loop.

**Worked example:**

```
let readings = [12, -3, 18, 0, 25]
var accepted: Int = 0
for reading in readings
    if reading < 0
        continue
    if reading == 0
        break
    print("Accepted " + str(reading))
    accepted = accepted + 1
print("Accepted count = " + str(accepted))
```

**Flow:** The negative value is ignored. The zero sentinel stops the loop, so values after zero are not processed.

**Choosing correctly:** Use continue for a recoverable item-level problem. Use break when the loop's task is complete or cannot safely continue.

**Common mistake:** Placing accumulator updates before validation can count skipped values. Update totals only after an item has passed the required checks.

**Practice:** Process a list of temperatures, skip values below -50, and stop at 999.

**Review question:** In a nested loop, which loop is exited by an unlabelled break? The nearest enclosing loop.

#### Lesson 25 Quiz and Answers

- **Q:** What does continue do?  
  **A:** Skips the rest of the current iteration.

- **Q:** What does break do?  
  **A:** Exits the nearest loop.

- **Q:** Which suits an invalid individual reading?  
  **A:** continue.

- **Q:** Which suits an end sentinel?  
  **A:** break.

- **Q:** Skip negatives and stop at zero.  
  **A:** Validate negatives before counting, then break on zero.

### Lesson 26: Nested Loops

**Learning objective:** Use one loop inside another, predict total iterations, and avoid unnecessary quadratic work.

**Worked example:**

```
var operations: Int = 0
for row in 1..=5
    for column in 1..=5
        let product = row * column
        print(str(row) + " x " + str(column) + " = " + str(product))
        operations = operations + 1
print("Operations = " + str(operations))
```

**Iteration count:** The outer loop runs 5 times and the inner loop runs 5 times for each outer iteration, producing 5 x 5 = 25 inner-body executions.

**Typical uses:** Tables, grids, matrix processing, combinations, and comparing each item with other items.

**Performance rule:** If the outer loop processes m values and the inner loop processes n values, the body runs approximately m * n times. Review large nested loops carefully.

**Common mistakes:** Reusing the same loop-variable name, resetting counters in the wrong scope, and assuming break exits every loop.

**Practice:** Print a 3-by-4 grid of coordinates and verify that exactly 12 coordinate pairs are produced.

#### Lesson 26 Quiz and Answers

- **Q:** What is a nested loop?  
  **A:** A loop inside another loop.

- **Q:** How many inner runs for 5 by 5?  
  **A:** 25.

- **Q:** Name one use.  
  **A:** Grids, tables, matrices, or combinations.

- **Q:** What does an unlabelled break exit?  
  **A:** The nearest enclosing loop.

- **Q:** Print a 3 by 4 coordinate grid.  
  **A:** The program should produce 12 pairs.

### Lesson 27: Loop Accumulators

**Learning objective:** Maintain totals, counts, minima, maxima, and averages while processing a sequence.

**Initialization rules:** Totals and counts usually start at 0. Minimum and maximum should be initialized from the first valid value, not from an arbitrary number that may distort the result.

**Worked example:**

```
let readings = [12, 18, 9, 21, 15]
var count: Int = 0
var total: Int = 0
var minimum: Int = 0
var maximum: Int = 0
for reading in readings
    if count == 0
        minimum = reading
        maximum = reading
    else
        if reading < minimum
            minimum = reading
        if reading > maximum
            maximum = reading
    total = total + reading
    count = count + 1
if count > 0
    let average = total / count
    print("Count=" + str(count) + ", Total=" + str(total) + ", Average=" + str(average) + ", Min=" + str(minimum) + ", Max=" + str(maximum))
else
    print("No valid readings")
```

**Empty-input rule:** Never divide by zero. Produce a clear no-data result when no valid values were accepted.

**Type note:** If fractional averages are required, use numeric types and conversion rules that preserve decimals rather than relying on integer division.

**Practice:** Process ten readings and independently verify the count, total, average, minimum, and maximum.

**Extension:** Add a rejected-value count without changing the accepted-value statistics.

#### Lesson 27 Quiz and Answers

- **Q:** What initial value suits a total?  
  **A:** 0.

- **Q:** How should minimum be initialized safely?  
  **A:** From the first valid value.

- **Q:** Why check count before average?  
  **A:** To avoid division by zero.

- **Q:** What five statistics are taught?  
  **A:** Count, total, average, minimum, and maximum.

- **Q:** Process ten readings.  
  **A:** Verify all statistics independently.

### Lesson 28: Module 4 Project

**Project objective:** Build a production-counter simulator that validates readings, skips invalid values, stops on a sentinel, and prints summary statistics.

**Scenario:** A packaging line reports sachet counts at fixed intervals. Positive values are valid production counts, negative values are invalid and must be skipped, and zero means the production run has ended.

**Requirements:**

- Store sample readings in a list.

- Use a loop to process each reading.

- Use continue for negative readings.

- Use break when zero is received.

- Track accepted count, rejected count, total production, minimum, maximum, and average.

- Handle an empty or all-invalid data set without division by zero.

**Reference implementation:**

```
fn production_report(readings: List<Int>) -> String
    var accepted: Int = 0
    var rejected: Int = 0
    var total: Int = 0
    var minimum: Int = 0
    var maximum: Int = 0
    for reading in readings
        if reading < 0
            rejected = rejected + 1
            continue
        if reading == 0
            break
        if accepted == 0
            minimum = reading
            maximum = reading
        else
            if reading < minimum
                minimum = reading
            if reading > maximum
                maximum = reading
        total = total + reading
        accepted = accepted + 1
    if accepted == 0
        return "No valid production data; rejected=" + str(rejected)
    let average = total / accepted
    return "Accepted=" + str(accepted) + ", Rejected=" + str(rejected) + ", Total=" + str(total) + ", Average=" + str(average) + ", Min=" + str(minimum) + ", Max=" + str(maximum)
```

**Test data:** Use [1200, 1180, -1, 1250, 0, 1300]. The value after zero must not be processed.

**Required test cases:** normal data; invalid values between valid values; zero as the first value; empty list; all-invalid list; and values after the sentinel.

**Acceptance criteria:** The report uses approved fn syntax, counts only accepted values, does not divide by zero, stops at the sentinel, and produces reproducible results for every test case.

**Extension challenge:** Add a target value and report how many accepted readings meet or exceed it.

#### Lesson 28 Quiz and Answers

- **Q:** What does zero mean in the project?  
  **A:** End of the production run.

- **Q:** What happens to negative readings?  
  **A:** They are rejected and skipped.

- **Q:** Which statistics are reported?  
  **A:** Accepted, rejected, total, average, minimum, and maximum.

- **Q:** How is empty valid data handled?  
  **A:** Report no valid data and do not divide.

- **Q:** Test values after the sentinel.  
  **A:** They must not be processed.

## Module 5: Collections (Lessons 29-35)

### Lesson 29: Lists

**Learning objective:** Create, inspect, update, append, remove, and safely traverse ordered values.

**Concept:** A list preserves insertion order and uses zero-based indexes. Use a typed list when all elements share one type, for example List<String>.

**Core operations:** list_len returns the element count; list_push appends; list_get reads by index; list_set replaces a value; and list_pop removes the final item.

**Worked example:**

```
fn show_tasks() -> Void
    let tasks: List<String> = ["Review batch class", "Check deviation", "Approve release"]
    list_push(tasks, "Archive documents")
    list_set(tasks, 1, "Assess deviation")
    for index in 0..list_len(tasks)
        print(str(index + 1) + ". " + str(list_get(tasks, index)))
```

**Safety rule:** A valid index is greater than or equal to zero and less than list_len(items). Check the boundary before calling list_get or list_set.

**Practice:** Add two tasks, replace one task, remove the final task, and print the remaining items with positions.

**Expected result:** Items remain ordered, numbering starts at 1 for the user, and no invalid index is accessed.

**Common mistakes:** Assuming the first index is 1, changing a list while iterating over its original length, and popping from an empty list.

**Checkpoint:** Explain why the display position is index + 1 while access still uses index.

#### Lesson 29 Quiz and Answers

- **Q:** Does a list preserve order?  
  **A:** Yes.

- **Q:** What is the first index?  
  **A:** 0.

- **Q:** How is a new item added?  
  **A:** Use the approved list append/push operation.

- **Q:** What makes an index valid?  
  **A:** It is at least 0 and below the list length.

- **Q:** Maintain a task list.  
  **A:** Add, replace, remove, and print remaining items safely.

### Lesson 30: Sets

**Learning objective:** Store unique values, test membership, and identify duplicates.

**Concept:** A set contains each distinct value once. It is ideal for equipment IDs, permissions, categories, and any rule where membership matters more than position.

**Core operations:** Use set_new, set_add, and set_has. The return value from set_add can be used to distinguish a new value from a duplicate.

**Worked example:**

```
fn count_duplicate_ids(ids: List<String>) -> Int
    let unique_ids: Set<String> = set_new()
    var duplicates: Int = 0
    for id in ids
        if set_has(unique_ids, id)
            duplicates = duplicates + 1
        else
            set_add(unique_ids, id)
    print("Unique IDs: " + str(list_len(ids) - duplicates))
    return duplicates
```

**Practice data:** Use ["F01", "F02", "F01", "P03", "F02"].

**Expected result:** Three unique IDs and two duplicate occurrences.

**Design note:** Do not rely on set iteration order unless the language specification explicitly guarantees it. Sort a converted list when stable reporting order is required.

**Common mistakes:** Using a list when repeated membership checks are needed, treating duplicate insertion as a second stored value, and assuming an index exists.

**Checkpoint:** Describe when a set is preferable to a list and when a list is still required.

#### Lesson 30 Quiz and Answers

- **Q:** What does a set prevent?  
  **A:** Duplicate stored values.

- **Q:** Does a set use indexes like a list?  
  **A:** No.

- **Q:** What is membership testing?  
  **A:** Checking whether a value is present.

- **Q:** When is a set better than a list?  
  **A:** When uniqueness and membership matter more than order.

- **Q:** Count duplicate equipment IDs.  
  **A:** Add unseen IDs and count already-present IDs.

### Lesson 31: Maps

**Learning objective:** Associate unique keys with values, update entries, detect missing keys, and iterate safely.

**Concept:** A map models a key-value lookup. Keys should be stable identifiers such as product codes; values hold the associated data such as price, name, or status.

**Core operations:** Use map_new, map_put, map_has, map_get, and map_keys.

**Worked example:**

```
fn find_price(code: String) -> String
    let prices: Map<String, Float> = map_new()
    map_put(prices, "ORS-20", 6.50)
    map_put(prices, "ORS-10", 3.75)
    if !map_has(prices, code)
        return "Product not found: " + str(code)
    return str(code) + " price = " + str(map_get(prices, code))
```

**Safe-access rule:** Check map_has before map_get when the key may be absent. This prevents a missing-key runtime error or ambiguous default.

**Iteration:** Retrieve keys with map_keys, then obtain each value with map_get. Sort keys first when report order must be reproducible.

**Practice:** Add a third product, update one price, look up an existing code, and test a missing code.

**Common mistakes:** Mixing key types, silently overwriting an existing key, and calling map_get without checking presence.

**Checkpoint:** Explain why a product code is a better key than a product description.

#### Lesson 31 Quiz and Answers

- **Q:** What does a map connect?  
  **A:** Keys to values.

- **Q:** Give a suitable product key.  
  **A:** A stable product code.

- **Q:** Why check key presence?  
  **A:** To handle a missing key safely.

- **Q:** Can inserting an existing key replace its value?  
  **A:** Yes, according to map update behavior.

- **Q:** Build a product-price map.  
  **A:** Add entries and test existing and missing lookups.

### Lesson 32: Tuples and Records

**Learning objective:** Group related values and choose between positional tuples and named records.

**Concept:** A tuple is compact and useful when positions are obvious and fixed. A record is clearer when each field has business meaning, especially when several fields share the same type.

**Tuple example:**

```
let range: (Float, Float) = (6.80, 7.20)
let minimum = range.0
let maximum = range.1
```

**Record example:**

```
class SampleResult
    sample_id: String
    result: Float
    unit: String
    status: String
fn display_sample(sample: SampleResult) -> Void
    print(str(sample.sample_id) + ": " + str(sample.result) + " " + str(sample.unit) + " [" + str(sample.status) + "]")
```

**Selection rule:** Use a tuple for a small local value with an obvious structure; use a record for domain data, public interfaces, persistence, or any structure likely to gain fields.

**Practice:** Create three SampleResult values and print only those whose status is "PASS".

**Validation:** Keep the unit consistent with the test method and calculate status from approved limits instead of typing it independently when possible.

**Common mistakes:** Swapping tuple positions, using vague field names, and allowing status to contradict the numeric result.

**Checkpoint:** Convert the tuple example into a named record and state which version is easier to maintain.

#### Lesson 32 Quiz and Answers

- **Q:** What identifies tuple values?  
  **A:** Their positions.

- **Q:** What identifies record values?  
  **A:** Named fields.

- **Q:** Which is clearer for domain data?  
  **A:** A named record.

- **Q:** Why can tuples be risky?  
  **A:** Similar positions may be swapped or misunderstood.

- **Q:** Model a sample result.  
  **A:** Use named fields for ID, result, unit, and status.

### Lesson 33: Collection Transformations

**Learning objective:** Transform collections with filtering, mapping, and aggregation while minimizing mutable state.

**Concept:** A collection pipeline separates three questions: which items are retained, how retained items are transformed, and how the final values are summarized.

**Filter and map example:**

```
let results: List<Float> = [98.0, 101.5, 96.2, 103.0]
let passing = results.filter(|x| x >= 97.0 && x <= 103.0)
let fractions = passing.map(|x| x / 100.0)
print(fractions)
```

**Aggregation example:**

```
fn average(values: List<Float>) -> Float
    if list_len(values) == 0
        return 0.0
    var total: Float = 0.0
    for value in values
        total = total + value
    return total / list_len(values)
```

**Pipeline order:** Filter before expensive transformations when rejected items do not need conversion. Aggregate only after confirming the resulting list is not empty.

**Practice:** Select results from 97.0% through 103.0%, convert them to fractions, and calculate the average percentage.

**Expected result:** The value 96.2 is excluded; the other three values are converted and averaged.

**Common mistakes:** Dividing by zero, changing the source list unexpectedly, filtering with the wrong boundary operator, and mixing percent values with fractions.

**Checkpoint:** Predict the output before running the pipeline and explain every retained or rejected item.

#### Lesson 33 Quiz and Answers

- **Q:** What does filter do?  
  **A:** Keeps items that satisfy a condition.

- **Q:** What does map do?  
  **A:** Transforms each item.

- **Q:** What does aggregation do?  
  **A:** Summarizes values, such as a total or average.

- **Q:** Why filter before an expensive transformation?  
  **A:** Rejected items do not need the work.

- **Q:** Select passing results and average them.  
  **A:** Filter inclusively, transform as required, then aggregate nonempty data.

### Lesson 34: Slices and Safe Access

**Learning objective:** Extract subsequences with explicit start and end boundaries and avoid invalid access.

**Concept:** list_slice(items, start, end) returns the half-open range [start, end): the start index is included and the end index is excluded.

**Worked example:**

```
fn edge_readings(readings: List<Float>) -> Void
    let count = list_len(readings)
    let first_end = if count < 5 { count } else { 5 }
    let last_start = if count < 5 { 0 } else { count - 5 }
    let first_five = list_slice(readings, 0, first_end)
    let last_five = list_slice(readings, last_start, count)
    print(first_five)
    print(last_five)
```

**Boundary rules:** Require 0 <= start <= end <= list_len(items). An empty slice is valid when start equals end.

**Copying note:** Confirm whether the Lumex runtime returns a copy or a view before relying on mutation or memory behavior. Treat the slice as an independent read-only result unless the specification states otherwise.

**Practice:** Test lists containing 0, 3, 5, and 12 readings. Verify that short lists do not produce a negative start index.

**Expected result:** For a 12-item list, the first slice contains indexes 0-4 and the last slice contains indexes 7-11.

**Common mistakes:** Treating the end index as inclusive, subtracting 5 from a list shorter than 5, and assuming slicing modifies the source.

**Checkpoint:** Write the boundaries for the middle three items of a seven-item list.

#### Lesson 34 Quiz and Answers

- **Q:** Is the slice end index included?  
  **A:** No.

- **Q:** What is a valid boundary rule?  
  **A:** 0 <= start <= end <= length.

- **Q:** Is an empty slice valid?  
  **A:** Yes, when start equals end.

- **Q:** What risk occurs with count - 5?  
  **A:** A negative start for short lists.

- **Q:** Extract first and last five safely.  
  **A:** Clamp boundaries for lists shorter than five.

### Lesson 35: Module 5 Project

**Project objective:** Build an inventory analyzer that combines lists, sets, maps, records, filtering, safe access, and aggregation.

**Scenario:** A factory inventory file contains repeated product codes, current quantity, reorder level, and unit price. The analyzer must produce a consistent management report and flag incomplete master data.

**Data model:**

```
class InventoryItem
    code: String
    name: String
    quantity: Int
    reorder_level: Int
    unit_price: Float
```

**Required functions:**

- fn unique_codes(items: List<InventoryItem>) -> Set<String>

- fn low_stock(items: List<InventoryItem>) -> List<InventoryItem>

- fn inventory_value(items: List<InventoryItem>) -> Float

- fn missing_codes(required: List<String>, available: Set<String>) -> List<String>

**Reference workflow:**

```
fn inventory_report(items: List<InventoryItem>, required: List<String>) -> Void
    let codes = unique_codes(items)
    let low = low_stock(items)
    let missing = missing_codes(required, codes)
    let value = inventory_value(items)
    print("Unique products: " + str(set_len(codes)))
    print("Low-stock products: " + str(list_len(low)))
    print("Total inventory value: " + str(value))
    print("Missing codes: " + str(missing))
```

**Validation rules:** Reject blank codes, negative quantities, negative reorder levels, and negative unit prices. Decide and document how duplicate codes are handled instead of silently double-counting them.

**Test data:** Include at least six rows, one duplicate code, two low-stock items, one zero-quantity item, and one required code absent from inventory.

**Required tests:** Empty inventory; all items sufficiently stocked; all items low; duplicate codes; missing master-data codes; zero price; and large quantities.

**Acceptance criteria:** The program uses approved fn syntax and .lumex files, reports deterministic results, avoids invalid access and division by zero, documents duplicate handling, and passes every test.

**Extension challenge:** Add category-level totals using a Map<String, Float> and sort the low-stock report by shortage quantity.

#### Lesson 35 Quiz and Answers

- **Q:** Which collections does the project combine?  
  **A:** Lists, sets, maps, and records.

- **Q:** What is low stock?  
  **A:** Quantity at or below the defined reorder rule.

- **Q:** How is inventory value calculated?  
  **A:** Sum quantity multiplied by unit price for valid items.

- **Q:** Why document duplicate handling?  
  **A:** To prevent silent double-counting.

- **Q:** Run the required tests.  
  **A:** Empty, duplicates, low stock, missing codes, zero price, and large quantities must behave predictably.

## Module 6: Functions and Modules (Lessons 36-42)

### Lesson 36: Declare Functions with fn

**Learning objective:** Define reusable behavior with **fn**, call functions with the correct arguments, and keep each function focused on one responsibility.

**Core syntax:**

```
fn greet(name: String) -> Void
    print("Hello, " + str(name) + "!")
```

**How it works:** The function name identifies the behavior, the parameter list declares required inputs, the return type follows **->**, and the body is defined by indentation. Use **Void** when the function performs an action but does not return a value.

**Worked example:**

```
fn greet(name: String) -> Void
    print("Hello, " + str(name) + "!")
greet("Amina")
greet("Rafiq")
greet("Nadia")
```

**Design rule:** A function should have one clear reason to change. Separate greeting, validation, calculation, and file operations instead of combining them in one large function.

**Naming guidance:** Use action-oriented names such as calculate_total, validate_batch, or print_summary. Avoid vague names such as do_it or process_data.

**Common mistakes:** Omitting parameter types, declaring the wrong return type, forgetting parentheses when calling the function, and using a function before its module is available.

**Checkpoint:** Explain why greet returns Void and identify what would change if it returned the greeting text instead of printing it.

#### Lesson 36 Quiz and Answers

- **Q:** Which keyword declares a function?  
  **A:** fn.

- **Q:** What belongs inside parentheses?  
  **A:** Typed parameters.

- **Q:** What follows the arrow?  
  **A:** The return type.

- **Q:** What type suits no returned value?  
  **A:** Void.

- **Q:** Create and call greet.  
  **A:** Declare one responsibility and call it with valid text.

### Lesson 37: Parameters and Return Values

**Learning objective:** Declare typed parameters, return calculated values, and make dependencies explicit through function inputs.

**Core syntax:**

```
fn calculate_total(price: Float, quantity: Int) -> Float
    return price * quantity
```

**Parameter behavior:** Parameters are local names initialized from call arguments. Their order and types must match the function declaration unless named arguments are used.

**Return behavior:** A non-Void function must return a value compatible with its declared return type on every valid execution path.

**Worked example:**

```
fn calculate_total(price: Float, quantity: Int) -> Float
    return price * quantity
let total = calculate_total(12.50, 4)
print(total)
```

**Multiple calculations:**

```
fn calculate_net(subtotal: Float, discount: Float) -> Float
    let safe_discount = if discount < 0.0 { 0.0 } else if discount > subtotal { subtotal } else { discount }
    return subtotal - safe_discount
```

**Dependency rule:** Pass price, quantity, tax rate, and other data into the function rather than reading hidden mutable globals. Explicit inputs make tests repeatable.

**Common mistakes:** Returning Int from a Float function, forgetting return, reversing argument order, and modifying external state while performing a calculation.

**Checkpoint:** Predict the result of calculate_total(7.25, 3) and state the expected type.

#### Lesson 37 Quiz and Answers

- **Q:** What is a parameter?  
  **A:** A typed input name.

- **Q:** What is an argument?  
  **A:** A value supplied at a call.

- **Q:** Must a non-Void function return a value?  
  **A:** Yes.

- **Q:** Why avoid hidden globals?  
  **A:** Explicit inputs make tests repeatable.

- **Q:** Test calculate_total three ways.  
  **A:** Verify normal, zero, and boundary inputs.

### Lesson 38: Optional and Named Arguments

**Learning objective:** Use default values for genuinely optional behavior and named arguments to make complex calls readable.

**Example declaration:**

```
fn build_report(data: List<String>, title: String = "Quality Report", page_size: String = "A4") -> String
    return str(title) + " | " + str(page_size) + " | Rows: " + str(list_len(data))
```

**Positional call:** build_report(rows) uses both defaults. build_report(rows, "Batch Review") replaces the title while retaining the default page size.

**Named call:**

```
let report = build_report(data: rows, page_size: "Letter", title: "Deviation Summary")
```

> **Current-core note:** Named arguments and default parameter values are target-profile extensions. The current Rust core requires positional arguments and explicit values at every call site. See [DECISIONS.md §5](DECISIONS.md#5-compiler-core-compatibility-matrix).

**When to use defaults:** Use them only when one value is safe and unsurprising for most callers. Do not hide required business decisions behind defaults.

**Ordering rule:** Place required parameters before optional parameters. After adopting named arguments in a call, keep the call style consistent and follow the compiler's argument-order rules.

**API design:** Named arguments are especially useful when several parameters have the same type, such as width, height, margin, and timeout.

**Common mistakes:** Giving required parameters defaults, using mutable objects as shared defaults, misspelling argument names, and relying on positional arguments for multiple Boolean options.

**Checkpoint:** Rewrite build_report(rows, "Audit", "A3") using named arguments.

#### Lesson 38 Quiz and Answers

- **Q:** What is a default argument?  
  **A:** A value used when the caller omits an optional input.

- **Q:** Why use named arguments?  
  **A:** To make calls clearer.

- **Q:** Where should required parameters appear?  
  **A:** Before optional parameters.

- **Q:** Should a required business decision be hidden by a default?  
  **A:** No.

- **Q:** Rewrite a report call with names.  
  **A:** Supply each value with its declared parameter name.

### Lesson 39: Scope and Lifetime

**Learning objective:** Distinguish local, block, and module scope; understand variable lifetime; and prevent accidental shadowing.

**Local scope:** Parameters and variables declared inside a function are available only within that function call.

**Block scope:** A binding declared inside an if, loop, or other nested block is available only in that block unless the language specification explicitly promotes it.

**Module scope:** A top-level declaration belongs to its module. Export it only when other modules need it.

**Worked example:**

```
let status = "module"
fn show_status() -> Void
    let status = "function"
    if true
        let status = "block"
        print(status)
    print(status)
show_status()
print(status)
```

**Trace:** The nested print reads "block", the function-level print reads "function", and the final print reads "module". Each inner declaration shadows the outer binding.

**Lifetime:** Function-local values normally exist for the duration of the call. Module-level values may remain available while the module is loaded.

**Safer naming:** Prefer block_status, calculated_status, or default_status when the distinction matters. Avoid shadowing important identifiers such as result, error, or configuration.

**Common mistakes:** Expecting a block variable outside its block, unintentionally changing a module variable, and using the same short name at several nesting levels.

**Checkpoint:** Identify which status binding is read at each print statement and explain why.

#### Lesson 39 Quiz and Answers

- **Q:** What is local scope?  
  **A:** Availability inside one function.

- **Q:** What is block scope?  
  **A:** Availability inside one nested block.

- **Q:** What is shadowing?  
  **A:** An inner binding hides an outer binding with the same name.

- **Q:** Why avoid unclear shadowing?  
  **A:** It makes behavior difficult to follow.

- **Q:** Trace three status bindings.  
  **A:** Identify the nearest visible binding at each print.

### Lesson 40: Pure Functions

**Learning objective:** Write deterministic functions for business rules and isolate input/output, time, randomness, and mutable state at system boundaries.

**Pure function:** A pure function returns the same output for the same inputs and has no observable side effects.

**Impure function:** Printing, reading a file, changing shared state, requesting the current time, or generating an uncontrolled random value creates an external effect or dependency.

**Pure calculation:**

```
fn is_passing(score: Float, pass_mark: Float) -> Bool
    return score >= pass_mark
```

**Effectful presentation:**

```
fn print_result(score: Float, pass_mark: Float) -> Void
    let passed = is_passing(score, pass_mark)
    if passed
        print("PASS")
    else
        print("FAIL")
```

**Why separation helps:** is_passing can be tested without capturing console output. The printing function remains small and coordinates the effect.

**Business-rule example:**

```
fn shortage(quantity: Int, reorder_level: Int) -> Int
    if quantity >= reorder_level
        return 0
    return reorder_level - quantity
```

**Boundary rule:** Read input once, validate it, pass ordinary values into pure functions, and perform output after the calculation succeeds.

**Common mistakes:** Reading globals inside calculations, printing from every helper, mutating an input collection, and treating a time-dependent function as deterministic.

**Checkpoint:** List the pure and impure parts of print_result and describe how you would unit-test each.

#### Lesson 40 Quiz and Answers

- **Q:** What is a pure function?  
  **A:** Same inputs give the same output with no observable side effect.

- **Q:** Is printing pure?  
  **A:** No.

- **Q:** Why isolate effects?  
  **A:** Pure rules become easier to test.

- **Q:** Is reading current time a hidden dependency?  
  **A:** Yes.

- **Q:** Separate pass calculation and printing.  
  **A:** Return Bool from one function and print in another.

### Lesson 41: Modules, Imports, and Exports

**Learning objective:** Organize related functions in .lumex modules, expose a small public API, and avoid circular imports.

**Example module: quality.lumex**

```
pub fn average(values: List<Float>) -> Float { if list_len(values) == 0 { return 0.0; } let total = 0.0; for value in values { total = total + value; } return total / list_len(values); } fn normalize(value: Float) -> Float { return if value < 0.0 { 0.0 } else { value }; }
```

**Main program: main.lumex**

```
import "quality.lumex"
let readings = [98.2, 99.1, 100.0]
print(average(readings))
```

**Public versus internal:** Export average because callers need it. Keep normalize internal when it is only an implementation detail.

**Module design:** Group code by responsibility, not merely by file size. Examples include quality.lumex, inventory.lumex, validation.lumex, and report.lumex.

**Import discipline:** Import only the keywords used by the caller. A small dependency surface reduces naming conflicts and makes refactoring safer.

**Circular-import prevention:** If module A imports B and B imports A, move shared types or utilities into a third lower-level module that both can import.

**Initialization caution:** Avoid important side effects at module load time. Prefer explicit setup functions so execution order remains clear.

**Common mistakes:** Exporting every helper, mixing user-interface and calculation code, using inconsistent file extensions, and creating dependency cycles.

**Checkpoint:** Decide which functions in a calculation module should be public and which should remain internal.

#### Lesson 41 Quiz and Answers

- **Q:** Why use modules?  
  **A:** To group related responsibilities.

- **Q:** What should be exported?  
  **A:** Only the required public API.

- **Q:** What is a circular import?  
  **A:** Modules depend on each other in a cycle.

- **Q:** How can a cycle be broken?  
  **A:** Move shared pieces to a lower-level module.

- **Q:** Import a quality calculation.  
  **A:** Export it from quality.lumex and import it into main.lumex.

### Supplementary Tutorial: Modules and Packages

**Learning objectives:** Understand the difference between a module and a package; declare modules; import and export keywords; design module boundaries; organize a package with a manifest and locked dependencies; and test, build, version, and share packages safely.

#### 1. A child-friendly picture

Think of a **module** as one labeled drawer containing related tools. A **package** is the whole toolbox: it contains several drawers, a label describing the toolbox, instructions, dependencies, tests, and version information. A project may produce one application package, one reusable library package, or several cooperating packages.

#### 2. Module anatomy

A source file should declare a clear module name, keep internal helpers private by default, and export only the functions or types other modules need. The guide uses the Edition 2.0 patterns **module**, **import**, **pub fn**, typed parameters, explicit return types, and 4-space indentation.

```
module school.math_tools
fn non_negative(value: Int) -> Int
    if value < 0
        return 0
    return value
pub fn add(left: Int, right: Int) -> Int
    return non_negative(left) + non_negative(right)
```

**Explanation:** **add** is public because another module needs it. **non_negative** remains internal because it is an implementation detail.

#### 3. Importing a public keyword

```
module school.main
import "math_tools.lumex"
fn main() -> Void
    let answer: Int = add(7, 5)
    print("Answer: " + str(answer))
    return
```

**Expected output:** Answer: 12.

#### 4. Recommended package structure

```
number_adventure/
  lumex.toml
  lumex.lock
  README.md
  lib/
    main.lumex
    math_tools.lumex
    text_tools.lumex
  tests/
    math_tools_test.lumex
  examples/
    quick_start.lumex
  assets/
```

- **lumex.toml:** package identity, supported SDK/runtime constraints, build targets, and direct dependencies.

- **lumex.lock:** exact resolved package versions when the installed package manager provides lock data.

- **src:** production modules.

- **test:** automated test modules.

- **examples:** small runnable demonstrations.

- **README.md:** purpose, setup, usage, API summary, compatibility, and support information.

#### 5. Module naming rules

- Choose names that reveal responsibility, such as **inventory.validation** or **school.math_tools**.

- Use one naming style consistently.

- Avoid names such as **stuff**, **misc**, or **everything**.

- Do not put UI, database, network, and calculation responsibilities in one module.

- Keep dependency direction simple: high-level orchestration may depend on lower-level rules, but the rules should not import the UI.

#### 6. Ten progressive module examples

- **Hello module:** declare **module school.hello** and print one greeting.

- **One helper:** create an internal helper and call it from an exported function.

- **Selective import:** import only **add**, not the whole module.

- **Two modules:** place calculations in math_tools.lumex and printing in report.lumex.

- **Shared model:** place a Product record in models.lumex and import it where required.

- **Validation boundary:** put input checks in validation.lumex and pure totals in calculations.lumex.

- **Error-aware API:** export a function returning Result instead of printing an error.

- **Test module:** import the public function into a test and check normal and boundary input.

- **Cycle repair:** move shared types from two mutually dependent modules into common_types.lumex.

- **Mini-library:** create a three-module library with a documented public API and example program.

#### 7. Package manifest and lock data

The exact manifest keys and package commands must follow the installed Lumex SDK release. Inspect **lumex.toml** in a generated project and run **lumex package --help** before copying command or key names. Conceptually, a manifest should identify the package name and version, supported Lumex/SDK range, package kind, entry module or library root, targets, direct dependencies, and build settings.

| Manifest concern | Purpose |
| --- | --- |
| Identity | Stable package name and semantic version. |
| Compatibility | Supported Lumex SDK/runtime versions and targets. |
| Dependencies | Direct packages and compatible version constraints. |
| Build | Entry module, library settings, features, and target options. |
| Metadata | Description, license, repository, and maintainers when publishing is intended. |

#### 8. Package workflow

- Create or initialize the project with the installed Lumex CLI.

- Inspect the generated **lumex.toml** rather than inventing unsupported fields.

- Add modules under the approved source directory.

- Format and check all .lumex source.

- Run unit and integration tests.

- Resolve dependencies and review changes to **lumex.lock**.

- Build from a clean workspace using locked dependencies.

- Create a package artifact and record its version and checksum.

- Test the artifact in a separate consumer project.

- Publish only after license, security, documentation, and compatibility review.

#### 9. Versioning

Use semantic versioning when the package ecosystem supports it: **MAJOR.MINOR.PATCH**. Increase PATCH for backward-compatible fixes, MINOR for backward-compatible features, and MAJOR for incompatible public-API changes. Before a stable 1.0 release, document how compatibility is handled because pre-1.0 packages may change more rapidly.

#### 10. Dependency safety

- Prefer the standard library or a small local module when practical.

- Add only packages with a clear need, compatible license, maintained release history, and acceptable security record.

- Review transitive dependencies, not only direct ones.

- Commit the manifest and lock data together.

- Use locked or frozen resolution in CI and release builds.

- Never put registry credentials or tokens in lumex.toml or .lumex source.

#### 11. Common mistakes and corrections

| Mistake | Correction |
| --- | --- |
| Exporting every helper | Expose the smallest useful public API. |
| Circular imports | Move common types or utilities to a lower-level module. |
| Module name does not match responsibility | Rename or split the module. |
| Floating dependency versions | Use compatible constraints and commit lock data. |
| Unreviewed package update | Review changelog, graph, license, vulnerabilities, tests, and performance. |
| Publishing secrets | Load credentials from approved protected configuration and inspect the artifact before publishing. |

#### 12. Guided mini-project: Number Adventure Package

- Create the package structure shown above.

- Implement public **add**, **multiply**, and **is_even** functions in math_tools.lumex.

- Keep one validation helper internal.

- Import the public functions into main.lumex.

- Add normal, zero, negative, and boundary tests.

- Add quick_start.lumex showing all public functions.

- Document the package API and expected outputs in README.md.

- Run formatting, checking, testing, dependency review, and a clean build.

#### 13. Module and Package Quiz with Answers

- **Question:** What is the simplest difference between a module and a package?  
  **Answer:** A module groups related source declarations; a package is the complete distributable project/library containing modules, metadata, dependencies, tests, and documentation.

- **Question:** Why should helpers remain internal?  
  **Answer:** A small public API is easier to understand, test, secure, and change.

- **Question:** What file normally describes the package?  
  **Answer:** lumex.toml.

- **Question:** What does lumex.lock protect?  
  **Answer:** Reproducible resolution by recording exact package versions, when lock data is supported.

- **Question:** How do you break a circular import?  
  **Answer:** Move shared declarations to a lower-level module that both modules can import.

- **Question:** What version change signals an incompatible public API?  
  **Answer:** A MAJOR version increase under semantic versioning.

- **Question:** Should a package token be stored in source code?  
  **Answer:** No. Use an approved protected secret store or environment.

- **Question:** Practical challenge: outline a reusable math package.  
  **Answer:** Include manifest, lock data, source modules, tests, examples, README, a minimal public API, and a clean build/test record.

### Lesson 42: Module 6 Project

**Project objective:** Refactor a single-file quality calculation program into tested .lumex modules using approved **fn** syntax, explicit dependencies, pure business rules, and a small public API.

**Scenario:** A program receives batch assay results, calculates the average, determines whether every result is within specification, and prints a concise release summary. The current version mixes input, calculations, validation, and printing in one file.

**Target structure:**

- models.lumex: shared records or type definitions.

- validation.lumex: boundary checks for empty batch IDs, empty result lists, and invalid limits.

- quality.lumex: pure average and compliance calculations.

- report.lumex: formatting and printing.

- main.lumex: orchestration only.

- quality_test.lumex: focused unit tests.

**Suggested data model:**

```
class BatchResult
    batch_id: String
    assays: List<Float>
    lower_limit: Float
    upper_limit: Float
```

**Required public functions:**

- fn validate_batch(batch: BatchResult) -> Bool

- fn average(values: List<Float>) -> Float

- fn all_within(values: List<Float>, lower: Float, upper: Float) -> Bool

- fn build_summary(batch: BatchResult) -> String

**Reference calculation:**

```
pub fn all_within(values: List<Float>, lower: Float, upper: Float) -> Bool
    for value in values
        if value < lower || value > upper
            return false
    return true
```

**Implementation sequence:**

- Copy the original program and record its expected outputs.

- Extract pure calculations into quality.lumex.

- Move input validation to validation.lumex.

- Move presentation logic to report.lumex.

- Export only functions required by other modules.

- Update main.lumex to import and coordinate the modules.

- Run the baseline cases and compare outputs.

**Required test data:** Include an empty result list, one result exactly at each limit, all results within range, one result below range, one result above range, and a multi-result batch with a known average.

**Acceptance criteria:** All source files use the .lumex extension; every function uses approved fn syntax and explicit types; calculations are not duplicated; pure rules do not print or read external state; no circular imports exist; all required tests pass; and the public API is documented.

**Extension challenge:** Add an optional report title and named page-size argument without changing the calculation modules.

**Review questions:** Which module owns validation? Which functions are pure? Which keywords are exported? What dependency direction prevents circular imports?

#### Lesson 42 Quiz and Answers

- **Q:** What is the project goal?  
  **A:** Refactor one file into tested modules.

- **Q:** Where do pure rules belong?  
  **A:** In calculation/domain modules.

- **Q:** What should main do?  
  **A:** Coordinate modules.

- **Q:** Are circular imports allowed?  
  **A:** No.

- **Q:** Prove the refactor.  
  **A:** Compare baseline output and pass all tests.

## Module 7: Errors, Nullable Values, and Testing (Lessons 43-49)

### Lesson 43: Understand Error Categories

**Learning objective:** Distinguish syntax, type, runtime, logic, and environment errors, then use the correct diagnostic method for each category.

**1. Syntax errors:** The parser cannot form a valid program. Typical causes include incorrect indentation, inconsistent block levels, misspelled keywords, or an invalid **fn** declaration. Fix the first parser error before later messages because one malformed token can create many secondary errors.

**Syntax example:**

```
fn add(a: Int, b: Int) -> Int
    return a + b
```

**2. Type errors:** The program is grammatically valid, but an expression has the wrong type. Check parameter types, return types, generic arguments, and conversions.

```
fn double(value: Int) -> Int
    return value * 2
let result = double("5")
```

The call passes a String where Int is required. Convert or validate the input before calling the function.

**3. Runtime errors:** Compilation succeeds, but execution reaches an unsafe operation such as division by zero, an out-of-range index, or unavailable external data. Reproduce the smallest failing input and inspect values immediately before the failure.

**4. Logic errors:** The program runs but produces the wrong answer. Compare actual and expected results with focused tests, especially boundary values.

**5. Environment errors:** The source may be correct while the compiler version, file path, permissions, module location, or configuration is wrong. Record the Lumex version and exact command, then verify the environment separately from the code.

**Troubleshooting workflow:**

- Read the first complete diagnostic.

- Classify the error category.

- Reduce the program to the smallest reproducible case.

- Change one cause at a time.

- Add a regression test after the fix.

**Practice:** Create one controlled example of each error category. For every example, record the symptom, category, root cause, correction, and prevention method.

**Checkpoint:** Why should a logic error normally be investigated with tests rather than parser diagnostics?

#### Lesson 43 Quiz and Answers

- **Q:** Name five error categories.  
  **A:** Syntax, type, runtime, logic, and environment.

- **Q:** Which error produces a wrong answer without crashing?  
  **A:** Logic error.

- **Q:** Which error includes incorrect indentation?  
  **A:** Syntax error.

- **Q:** Which tool finds boundary logic defects?  
  **A:** Focused tests.

- **Q:** Classify five controlled errors.  
  **A:** Record symptom, cause, fix, and prevention for each.

### Lesson 44: Optional Values

**Learning objective:** Represent absence explicitly with optional values rather than ambiguous sentinel values such as 0, -1, or an empty string.

An optional value has two valid states: a value is present, or no value is present. This forces the caller to handle absence consciously and prevents a valid business value from being confused with “not found.”

**Conceptual declaration:**

```
fn find_limit(product_code: String) -> Float?
    if product_code == "ORS"
        return 100.0
    return null
```

**Safe handling:**

```
let limit = find_limit("ORS")
if limit == null
    print("No limit has been configured")
else
    print("Limit: " + str(limit ?? 0.0))
```

Use nullable `T?` with explicit `null` checks; the compiler profile uses `null` rather than `Some`/`None`. The design principle is stable: the function's return type must advertise possible absence.

**Map lookup example:** A key lookup should return an optional result because the key may not exist. Handle the present and absent branches immediately unless absence is intentionally propagated to the caller.

**Good defaulting:** Apply a default only when the domain defines a genuinely safe default. A missing assay limit should usually be reported, not silently replaced with 0.0.

**Avoid forced extraction:** Do not unwrap an optional value before proving it is present. Forced extraction converts an expected absence into a runtime failure.

**Practice:** Implement a map lookup for product limits. Test an existing key, a missing key, and a key whose valid stored value is 0.0.

**Checkpoint:** Explain why 0.0 is a poor sentinel when zero can be a valid configured value.

#### Lesson 44 Quiz and Answers

- **Q:** What does a nullable value represent?  
  **A:** A present value or `null`.

- **Q:** Why avoid -1 as a missing sentinel?  
  **A:** It may be a valid value.

- **Q:** What represents presence?  
  **A:** A non-null value.

- **Q:** What represents absence?  
  **A:** `null`.

- **Q:** Handle a missing map key.  
  **A:** Check for null and handle both branches safely.

### Lesson 45: Results and Error Propagation

**Learning objective:** Return either a successful value or a structured error, preserve useful context, and propagate failures without hiding their origin.

> **Current-core note:** `Result<T, E>`, `Ok`, `Err`, and `?` are target-profile extensions; the current Rust core rejects `Result` as a type. On today's SDK, use nullable `T?` plus explicit validation, or return a small `class` and check its fields. See [DECISIONS.md §5](DECISIONS.md#5-compiler-core-compatibility-matrix).

Use a Result when an operation can fail for a reason the caller may need to inspect. A typical result has an Ok branch carrying the value and an Err branch carrying a typed error or descriptive message.

**Structured error model:**

```
class ParseError
    field: String
    input: String
    message: String
```

**Parsing function:**

```
fn parse_quantity(text: String) -> Result<Int, ParseError >
    if text == ""
        return Err(ParseError { field: "quantity", input: text, message: "value is required" })
    return parse_int(text)
```

Adapt the constructor and standard parsing call to the current Lumex runtime API. Keep the public contract explicit even if the internal parser returns a simpler error.

**Handling a result:**

```
match parse_quantity("25")
    Ok(value) => print(value)
    Err(error) => print(error.field + ": " + error.message)
```

**Error propagation:** When a lower-level operation fails, return the failure to the caller with added context such as the field name, record number, or file name. Do not replace every error with a generic “operation failed.”

**Design rule:** Expected validation and parsing failures belong in Result values. Truly unrecoverable internal invariant failures may justify stopping execution, but they should remain rare.

**Practice:** Parse quantity text, reject empty and non-numeric inputs, and preserve the original input in the error. Add one caller that handles the error and one that propagates it.

**Checkpoint:** What context should be added when a row-level parsing error is propagated from a file-import function?

#### Lesson 45 Quiz and Answers

- **Q:** What does Result represent?  
  **A:** Success or structured failure.

- **Q:** What carries success?  
  **A:** Ok(value).

- **Q:** What carries failure?  
  **A:** Err(error).

- **Q:** Why preserve context?  
  **A:** It makes the failure diagnosable.

- **Q:** Parse a quantity.  
  **A:** Return Ok for valid text and a field-specific Err otherwise.

### Lesson 46: Defensive Validation

**Learning objective:** Validate untrusted data at system boundaries so the internal program can rely on clear invariants.

Boundary validation belongs where data enters the system: command-line input, files, forms, APIs, configuration, or database records. Validate once, return structured errors, and avoid scattering the same checks throughout business logic.

**Validation model:**

```
class ValidationError
    field: String
    code: String
    message: String
```

**Example validator:**

```
fn validate_order(id: String, quantity: Int, start_day: Int, end_day: Int) -> List<ValidationError >
    let errors = []
    if id == ""
        errors.push(ValidationError { field: "id", code: "REQUIRED", message: "ID is required" })
    if quantity < 0
        errors.push(ValidationError { field: "quantity", code: "NEGATIVE", message: "Quantity cannot be negative" })
    if end_day < start_day
        errors.push(ValidationError { field: "date_range", code: "ORDER", message: "End date precedes start date" })
    return errors
```

Use runtime-supported list construction and append operations. The important behavior is to return deterministic, field-specific failures.

**Validation layers:** First check presence and basic format, then ranges, then cross-field rules, and finally external references. This order avoids misleading downstream errors.

**Normalization:** Trim and normalize input only when the rule is explicit. Never silently change a value in a way that alters business meaning.

**Fail-fast versus accumulation:** Fail fast when continuing would be unsafe. Accumulate errors for forms and records when users benefit from seeing all correctable issues together.

**Practice:** Validate empty IDs, negative quantities, and impossible date ranges. Test each rule alone and a case containing all three failures.

**Checkpoint:** Which validations can be performed without external access, and which require a repository or service lookup?

#### Lesson 46 Quiz and Answers

- **Q:** Where should untrusted data be validated?  
  **A:** At system boundaries.

- **Q:** Which check comes first?  
  **A:** Presence and basic format.

- **Q:** When should errors be accumulated?  
  **A:** When users benefit from seeing all correctable issues.

- **Q:** Should validation silently change meaning?  
  **A:** No.

- **Q:** Validate an order.  
  **A:** Check ID, quantity, and cross-field date rules.

### Lesson 47: Unit Tests

**Learning objective:** Write repeatable unit tests that isolate one behavior, follow Arrange-Act-Assert, and use names that describe the expected result.

A unit test should be fast, deterministic, and independent. It should call a small unit of behavior directly without relying on the network, current time, random values, or shared mutable state unless those dependencies are controlled.

**Function under test:**

```
fn is_within_spec(value: Float, lower: Float, upper: Float) -> Bool
    return value >= lower && value <= upper
```

**Example tests:**

```
test fn value_inside_limits_returns_true()
    let actual = is_within_spec(99.5, 95.0, 105.0)
    assert_equal(true, actual)
```

```
test fn lower_limit_is_inclusive()
    let actual = is_within_spec(95.0, 95.0, 105.0)
    assert_equal(true, actual)
```

```
test fn value_above_upper_limit_returns_false()
    let actual = is_within_spec(105.1, 95.0, 105.0)
    assert_equal(false, actual)
```

Use the test declaration and assertion names implemented by the current Lumex test runner. Keep the test intent, inputs, and expected result unchanged if the runner uses different keywords.

**Arrange:** Create inputs and expected values. **Act:** Call exactly the behavior under test. **Assert:** Compare the observable result with the expectation.

**Coverage priorities:** Include normal success, expected failure, exact boundaries, empty input, and prior defects. Code coverage percentages are useful signals, but meaningful behavioral cases matter more than executing every line.

**Practice:** Test passing, failing, lower-boundary, and upper-boundary values for **is_within_spec**. Intentionally introduce a defect and confirm the correct test fails.

**Checkpoint:** Why is a test containing several unrelated assertions harder to diagnose?

#### Lesson 47 Quiz and Answers

- **Q:** What are the three test phases?  
  **A:** Arrange, Act, Assert.

- **Q:** Should a unit test depend on the network?  
  **A:** No, unless controlled by a test double.

- **Q:** What boundary belongs in a spec test?  
  **A:** Exact lower and upper limits.

- **Q:** Why name tests clearly?  
  **A:** Failures explain the expected behavior.

- **Q:** Introduce one defect.  
  **A:** The relevant test must fail, then pass after correction.

### Lesson 48: Test Fixtures and Parameterized Cases

**Learning objective:** Reuse setup safely with fixtures and execute the same rule across a table of inputs without duplicating test code.

A fixture creates known test data or dependencies. Keep fixtures minimal, immutable where possible, and local to the tests that need them. A large shared fixture can hide important differences between cases.

**Reusable fixture:**

```
fn standard_grade_limits() -> List<Int >
    return [80, 70, 60, 50]
```

**Function under test:**

```
fn grade(score: Int) -> String
    if score >= 80
        return "A"
    if score >= 70
        return "B"
    if score >= 60
        return "C"
    if score >= 50
        return "D"
    return "F"
```

**Parameterized cases:**

| Score | Expected grade | Purpose |
| --- | --- | --- |
| 80 | A | Exact A cutoff |
| 79 | B | Immediately below A |
| 70 | B | Exact B cutoff |
| 60 | C | Exact C cutoff |
| 50 | D | Exact D cutoff |
| 49 | F | Immediately below passing |

**Table-driven execution:**

```
for case in cases
    let actual = grade(case.score)
    assert_equal(case.expected, actual)
```

Use the parameterized-test syntax supported by the current Lumex test framework. Ensure a failure identifies the input case, not only the loop line.

**Fixture discipline:** Reset mutable state before each test, avoid order dependence, and never let one test's output become another test's input.

**Practice:** Build a grade table covering every cutoff, one value immediately below each cutoff, and representative minimum and maximum inputs.

**Checkpoint:** When is a parameterized test clearer than several separately named tests, and when are separate tests preferable?

#### Lesson 48 Quiz and Answers

- **Q:** What is a fixture?  
  **A:** Known reusable test setup or data.

- **Q:** What is a parameterized test?  
  **A:** One rule run against many input cases.

- **Q:** Should tests depend on order?  
  **A:** No.

- **Q:** Why identify the failing case?  
  **A:** To diagnose the exact input.

- **Q:** Cover grade cutoffs.  
  **A:** Include each cutoff and an immediately lower value.

### Lesson 49: Module 7 Project

**Project objective:** Build a resilient delimited-text parser and validator that uses optional values, structured results, defensive validation, and comprehensive repeatable tests.

**Scenario:** Import product records containing product code, batch ID, quantity, manufacture day, expiry day, and an optional assay value. The program must separate parsing failures from business-rule failures and report the row and field for every problem.

**Suggested input:**

ORS-10,B24001,5000,100,730,99.4  
ORS-10,B24002,-5,100,90,  
ORS-10,,2500,100,730,abc

**Suggested data model:**

```
class ProductRow
    product_code: String
    batch_id: String
    quantity: Int
    manufacture_day: Int
    expiry_day: Int
    assay: Float?
class ImportError
    row: Int
    field: String
    code: String
    input: String
    message: String
```

**Required functions:**

- fn split_row(line: String) -> Result<List<String>, ImportError>

- fn parse_optional_assay(text: String) -> Result<Float?, ImportError>

- fn parse_product_row(line: String, row_number: Int) -> Result<ProductRow, List<ImportError>>

- fn validate_product_row(row: ProductRow, row_number: Int) -> List<ImportError>

- fn import_rows(lines: List<String>) -> Result<List<ProductRow>, List<ImportError>>

**Business rules:** Product code and batch ID are required; quantity must be greater than zero; expiry day must not precede manufacture day; assay may be absent, but when present it must parse as a Float and fall within the configured range.

**Implementation sequence:**

- Define records and error codes before writing the parser.

- Split each row and verify the exact field count.

- Parse primitive values into Result values without losing the original text.

- Convert a blank assay to null and a valid assay to a present Float value.

- Construct ProductRow only after required fields parse successfully.

- Apply business validation and accumulate field-specific errors.

- Import multiple rows while retaining row numbers.

- Print a concise summary without embedding presentation logic in parser functions.

**Minimum test matrix:**

| Case | Expected outcome |
| --- | --- |
| Fully valid row | Ok ProductRow |
| Blank optional assay | Ok with assay null |
| Non-numeric assay | Err for assay parsing |
| Missing batch ID | Err with REQUIRED code |
| Zero quantity | Err at lower boundary |
| Negative quantity | Err with quantity field |
| Expiry before manufacture | Err with date-range code |
| Wrong field count | Err before typed parsing |
| Assay exactly at each limit | Accepted when limits are inclusive |
| Several invalid rows | All errors retain correct row numbers |

**Acceptance criteria:** All files use the .lumex extension; functions use approved **fn** syntax and explicit types; absence is modeled explicitly; errors contain row, field, code, input, and message; parser and validator are pure; valid, invalid, missing, and boundary cases are repeatable; and tests do not depend on execution order.

**Extension challenge:** Add a header row and return an error when required column names are missing or duplicated.

**Review questions:** Which failures are syntax or type errors during development? Which become Result values at runtime? Where are optional values introduced? Which validations belong at the system boundary?

#### Lesson 49 Quiz and Answers

- **Q:** What does the project build?  
  **A:** A resilient parser and validator.

- **Q:** How is optional assay represented?  
  **A:** Nullable Float (`Float?`).

- **Q:** What error context is required?  
  **A:** Row, field, code, input, and message.

- **Q:** Which cases must be tested?  
  **A:** Valid, invalid, missing, and boundary cases.

- **Q:** Run a mixed import.  
  **A:** Every row must return a typed value or a specific error.

## Module 8: Data Modeling and Object-Oriented Features (Lessons 50-56)

### Lesson 50: Structs

**Learning objectives:** Define named data structures, create valid values, access and update fields, and choose a struct instead of unrelated variables or loosely typed maps.

#### 50.1 Why structs matter

A struct groups related values under one type. It gives each field a name and a declared type, so the compiler can reject incomplete or incompatible data before the program runs. Use a struct when several values describe one business object such as a product, supplier, batch, or test result.

#### 50.2 Declaring and constructing a struct

```
class Product
    code: String
    name: String
    unit_price: Float
    active: Bool
```

```
let ors = Product { code: "ORS-10", name: "Oral Rehydration Salts", unit_price: 12.50, active: true }
```

Construction must supply every required field with a compatible value. Field names make the value self-documenting and avoid errors caused by positional arguments.

#### 50.3 Reading and updating fields

```
print(ors.code)
let selling_price = ors.unit_price * 1.15
ors.active = false
```

Read a field with dot notation. Update a field only when the binding and the language's mutability rules permit it. If a product identity must never change, expose controlled operations instead of allowing unrestricted field updates.

#### 50.4 Worked example

```
fn describe_product(product: Product) -> String
    let status = if product.active { "active" } else { "inactive" }
    return product.code + " - " + product.name + " (" + status + ")"
```

The function accepts one coherent Product value rather than four separate parameters. This reduces parameter-order mistakes and makes future additions easier.

#### 50.5 Common mistakes

- Omitting a required field during construction.

- Assigning a value of the wrong type, such as text to unit_price.

- Using inconsistent field names across records.

- Making every field freely mutable and allowing invalid states.

#### 50.6 Guided practice

Model Product with code, name, unit_price, and active fields. Create two products, print their codes, calculate a 10% discounted price, and deactivate one product. Add tests for construction and the discount calculation.

**Checkpoint:** Why is Product safer than passing code, name, price, and status as four unrelated arguments?

#### Lesson 50 Quiz and Answers

- **Q:** What does a struct/record group?  
  **A:** Related named typed fields.

- **Q:** Why prefer named fields?  
  **A:** They reduce position mistakes.

- **Q:** Must required fields be supplied?  
  **A:** Yes.

- **Q:** What accesses a field?  
  **A:** Dot notation.

- **Q:** Create Product.  
  **A:** Supply valid code, name, price, and active fields.

### Lesson 51: Methods

**Learning objectives:** Attach behavior to a type, distinguish instance methods from standalone functions, use self correctly, and keep domain calculations testable.

> **Current-core note:** Class methods and `self` are target-profile extensions. The current Rust core treats `class` as a record with fields only; use standalone functions that take the record as the first parameter. Store methods are parsed as opaque UI overlays. See [DECISIONS.md §5](DECISIONS.md#5-compiler-core-compatibility-matrix).

#### 51.1 Methods and responsibility

A method is a function associated with a type. Put behavior in a method when it naturally depends on that value's fields or protects the type's rules. Keep unrelated workflows as standalone functions.

#### 51.2 Defining a method

```
class InventoryItem
    code: String
    quantity: Int
    unit_cost: Float
impl InventoryItem
    fn total_value(self) -> Float
        return self.quantity as Float * self.unit_cost
```

```
let item = InventoryItem { code: "ORS-10", quantity: 5000, unit_cost: 8.25 }
print(item.total_value())
```

The receiver self represents the current InventoryItem. The method reads its fields and returns a calculated value without changing the object.

#### 51.3 Methods that change state

impl InventoryItem {  
```
fn add_stock(self, amount: Int) -> Result<InventoryItem, String>
    if amount <= 0
        return Err("amount must be positive")
    return Ok(InventoryItem { code: self.code, quantity: self.quantity + amount, unit_cost: self.unit_cost })
```

Returning a validated new value makes the state transition explicit. If Lumex later supports controlled mutable receivers, use them only when mutation is clearer and invariants remain protected.

#### 51.4 Testing methods

Test normal, boundary, and invalid cases. For total_value, verify zero quantity, one unit, and a representative large quantity. For add_stock, verify that zero and negative amounts return errors.

#### 51.5 Common mistakes

- Creating a method that performs unrelated file, network, or user-interface work.

- Changing fields without validating the resulting state.

- Hiding expensive work behind a method name that looks like a simple property.

- Mixing printing with calculation, which makes testing harder.

#### 51.6 Guided practice

Add total_value and add_stock behavior to InventoryItem. Then add a has_stock method returning Bool and tests for all three methods.

**Checkpoint:** Should a function that sends an inventory report by email be an InventoryItem method? Explain the responsibility boundary.

#### Lesson 51 Quiz and Answers

- **Q:** What is a method?  
  **A:** Behavior associated with a type.

- **Q:** What does self represent?  
  **A:** The current instance.

- **Q:** Should total_value print?  
  **A:** No; it should return the calculation.

- **Q:** Why validate state changes?  
  **A:** To protect invariants.

- **Q:** Test total_value.  
  **A:** Cover zero, one, and representative quantity.

### Lesson 52: Enums and Variants

**Learning objectives:** Represent a closed set of alternatives, attach data to variants, handle every case explicitly, and use enums to prevent invalid states.

#### 52.1 Closed states

An enum defines the complete set of values a type may hold. This is safer than free-form status strings, where spelling differences such as "Released" and "released" can create hidden defects.

#### 52.2 Basic enum

> **Current-core note:** Enum declarations and pattern matching are target-profile extensions. The current Rust core recognizes `lx_enum Name { Variant, ... }` and requires brace-delimited `match` arms; indentation `match` is not accepted. See [DECISIONS.md §5](DECISIONS.md#5-compiler-core-compatibility-matrix).

enum BatchStatus { Draft; UnderReview; Released; Rejected; }

```
let status = BatchStatus::Draft
```

The value must be one declared variant. Adding a new variant later causes exhaustive match expressions to identify code that needs updating.

#### 52.3 Pattern matching

```
fn status_label(status: BatchStatus) -> String
    match status
        BatchStatus::Draft => "Draft",
        BatchStatus::UnderReview => "Under review",
        BatchStatus::Released => "Released",
        BatchStatus::Rejected => "Rejected"
```

An exhaustive match documents all allowed outcomes. Avoid a catch-all branch when each variant requires distinct business behavior.

#### 52.4 Variants carrying data

enum ReviewOutcome { Pending; Approved(String); Rejected(String); }

```
let outcome = ReviewOutcome::Rejected("Assay outside specification")
```

Data-carrying variants keep the outcome and its supporting information together. Choose field types that express the actual requirement, such as a reviewer ID or rejection reason.

#### 52.5 State-transition rules

Do not allow arbitrary assignment between statuses. Define a transition function that explicitly permits Draft to UnderReview, UnderReview to Released, and UnderReview to Rejected, while rejecting invalid transitions such as Released to Draft.

#### 52.6 Common mistakes and practice

- Using strings where the set of values is known.

- Adding a default match branch that hides unhandled variants.

- Combining unrelated dimensions in one enum.

- Allowing status changes without authorization or validation.

Define BatchStatus and implement status_label and can_transition. Test every allowed and rejected transition.

**Checkpoint:** What compiler-supported benefit appears when a fifth status is added?

#### Lesson 52 Quiz and Answers

- **Q:** What does an enum define?  
  **A:** A closed set of valid alternatives.

- **Q:** Why prefer it to status text?  
  **A:** It prevents invalid spellings and values.

- **Q:** What should match do?  
  **A:** Handle every relevant variant.

- **Q:** Can a variant carry data?  
  **A:** Yes.

- **Q:** Test transitions.  
  **A:** Verify every allowed and rejected status change.

### Lesson 53: Traits and Interfaces

**Learning objectives:** Define a shared behavioral contract, implement it for multiple types, accept values through that contract, and avoid forcing unrelated data into one hierarchy.

#### 53.1 Contract over implementation

A trait specifies behavior without prescribing storage. Different types can satisfy the same trait while keeping their own fields and internal logic. This supports polymorphism while preserving static type checking.

#### 53.2 Declaring and implementing a trait

trait Printable {  
```
fn render(self) -> String
```

```
class BatchReport
    batch_id: String
    status: BatchStatus
class InventoryReport
    item_count: Int
    total_value: Float
impl Printable for BatchReport
    fn render(self) -> String
        return "Batch " + self.batch_id + ": " + status_label(self.status)
impl Printable for InventoryReport
    fn render(self) -> String
        return "Items: " + self.item_count + ", value: " + self.total_value
```

#### 53.3 Consuming a trait

```
fn print_report<T: Printable>(report: T)
    print(report.render())
```

The function depends only on the Printable behavior. It remains reusable for future report types without knowing their fields.

#### 53.4 Designing good traits

Keep a trait focused. A Printable contract should render content, not also save files, approve batches, and send network requests. Prefer small traits that remain meaningful for every implementing type.

#### 53.5 Common mistakes

- Creating a trait with many unrelated methods.

- Using a trait when only one type will ever need the behavior.

- Implementing the contract inconsistently, such as returning empty output for one type.

- Depending on concrete fields that are not part of the trait.

#### 53.6 Guided practice

Implement Printable for BatchReport and InventoryReport. Write print_report, verify both outputs, and add a third type without changing print_report.

**Checkpoint:** What does the caller know about a Printable value, and what details remain hidden?

#### Lesson 53 Quiz and Answers

- **Q:** What is a trait/interface?  
  **A:** A shared behavior contract.

- **Q:** Does it require identical fields?  
  **A:** No.

- **Q:** What should Printable do?  
  **A:** Produce a readable representation.

- **Q:** Why keep traits small?  
  **A:** They remain meaningful and reusable.

- **Q:** Add a third Printable.  
  **A:** Implement the contract without changing the generic printer.

### Lesson 54: Generics

**Learning objectives:** Parameterize functions and types, apply useful constraints, preserve type safety, and recognize when generics improve reuse versus obscure intent.

#### 54.1 The duplication problem

Without generics, identical algorithms may be copied for String, Int, Product, and other types. A generic parameter represents a type selected by the caller while the compiler still checks every use.

#### 54.2 A generic function

```
fn first_or_none<T>(items: List<T>) -> T?
    if items.length == 0
        return null
    return items[0]
```

```
let first_code = first_or_none(["ORS-10", "ORS-20"])
let first_quantity = first_or_none([100, 200, 300])
```

The same implementation works for any element type because it only checks length and returns an existing item.

#### 54.3 Adding constraints

```
fn print_first<T: Printable>(items: List<T>)
    if items.length > 0
        print(items[0].render())
    else
        print("No items")
```

The Printable constraint allows the function to call render. Add constraints only for operations the implementation actually needs.

#### 54.4 Generic records

```
class Page<T>
    items: List<T>
    page_number: Int
    total_pages: Int
```

A generic record is useful when the container structure is stable but its payload varies.

#### 54.5 Common mistakes

- Using a generic when one clear concrete type is sufficient.

- Adding broad constraints that unnecessarily reject valid types.

- Assuming all values support comparison, printing, or arithmetic without declaring a constraint.

- Returning a sentinel value instead of a nullable T? for an empty list.

#### 54.6 Guided practice

Implement first_or_none, last_or_none, and a generic Page<T>. Test empty, one-item, and multi-item lists for at least two element types.

**Checkpoint:** Why can first_or_none work without knowing anything about T?

#### Lesson 54 Quiz and Answers

- **Q:** What does a generic parameter represent?  
  **A:** A type chosen by the caller.

- **Q:** Why use generics?  
  **A:** Reuse logic with type safety.

- **Q:** What is a constraint?  
  **A:** Required behavior for a generic type.

- **Q:** Why return a nullable T for the first item?  
  **A:** The list may be empty.

- **Q:** Test first_or_none.  
  **A:** Cover empty, one, and many items for two types.

### Lesson 55: Composition and Encapsulation

**Learning objectives:** Build larger models from smaller types, hide representation details, enforce invariants at construction boundaries, and prefer composition to rigid inheritance.

#### 55.1 Composition

Composition means that one type contains another type. A Supplier has an Address rather than duplicating address fields or inheriting from Address. Each component keeps one clear responsibility.

#### 55.2 Encapsulated value object

```
class Address
    line1: String
    city: String
    postal_code: String
```

```
fn create_address(line1: String, city: String, postal_code: String) -> Result<Address, String>
    if line1.trim() == ""
        return Err("address line is required")
    if city.trim() == ""
        return Err("city is required")
    if postal_code.trim() == ""
        return Err("postal code is required")
    return Ok(Address { line1: line1.trim(), city: city.trim(), postal_code: postal_code.trim() })
```

The constructor validates and normalizes input before an Address exists. Callers should not bypass it if they could create an invalid value.

#### 55.3 Composing Supplier

```
class Supplier
    code: String
    name: String
    address: Address
    approved: Bool
```

```
fn create_supplier(code: String, name: String, address: Address) -> Result<Supplier, String>
    if code.trim() == ""
        return Err("supplier code is required")
    if name.trim() == ""
        return Err("supplier name is required")
    return Ok(Supplier { code: code.trim(), name: name.trim(), address: address, approved: false })
```

A newly created supplier begins unapproved. Approval should occur through a controlled method that can later enforce authorization and evidence requirements.

#### 55.4 Encapsulation guidelines

- Validate at the boundary where a value is created or changed.

- Expose intention-revealing operations such as approve or change_address.

- Keep fields private when direct changes could violate invariants.

- Return Result for operations that can legitimately fail.

#### 55.5 Guided practice

Compose Address into Supplier. Add create_address, create_supplier, approve, and change_address operations. Test blank inputs, the default approval state, and a valid address change.

**Checkpoint:** Which invalid states become impossible when callers must use validated constructors?

#### Lesson 55 Quiz and Answers

- **Q:** What is composition?  
  **A:** One type contains another type.

- **Q:** Why use validated constructors?  
  **A:** They block invalid states.

- **Q:** What does encapsulation protect?  
  **A:** Representation and invariants.

- **Q:** Should new suppliers start approved?  
  **A:** Not in the stated design.

- **Q:** Compose Address into Supplier.  
  **A:** Construct a valid Address first, then a valid Supplier.

### Lesson 56: Module 8 Project

**Project objective:** Build a small quality workflow that integrates structs, methods, enums, traits, generics, composition, encapsulation, Results, and automated tests.

#### 56.1 Scenario

A batch record moves from Draft to UnderReview and then to Released or Rejected. Every transition must be validated. The workflow must produce a printable summary and retain an audit entry containing the previous status, new status, actor, and reason.

#### 56.2 Required model

enum BatchStatus { Draft; UnderReview; Released; Rejected; }  
```
class AuditEntry
    from: BatchStatus
    to: BatchStatus
    actor: String
    reason: String
class Batch
    id: String
    product_code: String
    quantity: Int
    status: BatchStatus
    history: List<AuditEntry>
```

Construct Batch through a validated function. Reject blank IDs, blank product codes, and non-positive quantities. New batches must always start in Draft with an empty history.

#### 56.3 Transition rules

| From | Allowed destination | Additional rule |
| --- | --- | --- |
| Draft | UnderReview | Actor is required |
| UnderReview | Released | Release reason or reference is required |
| UnderReview | Rejected | Rejection reason is required |
| Released or Rejected | None | Final in this project |

#### 56.4 Core operation

```
fn transition(batch: Batch, next: BatchStatus, actor: String, reason: String) -> Result<Batch, String>
    if actor.trim() == ""
        return Err("actor is required")
    if !can_transition(batch.status, next)
        return Err("invalid status transition")
    if (next == BatchStatus::Released || next == BatchStatus::Rejected) && reason.trim() == ""
        return Err("reason is required")
    let entry = AuditEntry { from: batch.status, to: next, actor: actor.trim(), reason: reason.trim() }
    return Ok(Batch { id: batch.id, product_code: batch.product_code, quantity: batch.quantity, status: next, history: batch.history.append(entry) })
```

#### 56.5 Printable summary

Implement Printable for Batch. The summary should include batch ID, product code, quantity, current status, and history count. Keep rendering separate from transition validation.

#### 56.6 Generic workflow result

```
class WorkflowResult<T>
    value: T
    warnings: List<String>
```

Use WorkflowResult<Batch> when a successful transition may also produce non-blocking warnings. Do not use warnings to hide errors that should reject the transition.

#### 56.7 Implementation sequence

- Define BatchStatus, AuditEntry, Batch, and WorkflowResult<T>.

- Implement validated batch construction.

- Implement can_transition and transition.

- Implement Printable for Batch.

- Create a demonstration that submits and releases one batch.

- Add unit and workflow tests.

#### 56.8 Minimum test set

- Valid batch construction and rejection of blank or non-positive inputs.

- Draft to UnderReview succeeds and appends one audit entry.

- UnderReview to Released succeeds with a reason.

- UnderReview to Rejected succeeds with a reason.

- Draft directly to Released fails.

- Released to any other state fails.

- Blank actor or required reason fails.

- Printable output contains the batch ID and current status.

#### 56.9 Completion criteria

The project is complete when all invalid states are blocked at construction or transition boundaries, every successful transition creates an audit entry, summaries are printable through the trait, generic workflow results compile for Batch, and the complete test suite passes.

**Extension challenge:** Add role-based authorization without placing user-interface or database logic inside Batch.

#### Lesson 56 Quiz and Answers

- **Q:** What workflow is modeled?  
  **A:** Draft, review, release, or rejection.

- **Q:** What records each transition?  
  **A:** An audit entry.

- **Q:** Can Draft go directly to Released?  
  **A:** No.

- **Q:** What must rejection include?  
  **A:** A reason.

- **Q:** Prove state safety.  
  **A:** Pass all valid and invalid transition tests.

## Module 9: Files, JSON, Databases, and Networking (Lessons 57-63)

### Lesson 57: Read and Write Files

**Goal:** Open, read, write, append, and close files safely while handling I/O errors.

#### 57.1 Core file operations

Use text-file functions for configuration, reports, logs, and interchange data. The standard workflow is: build the path, perform the operation, check the Result, and report enough context to diagnose failure.

```
fn save_report(path: String, body: String) -> Result<Bool, String>
    fs_write_text(path, body)?
    return Ok(true)
```

```
fn load_report(path: String) -> Result<String, String>
    let text = fs_read_text(path)?
    return Ok(text)
```

#### 57.2 Write, overwrite, and append

**fs_write_text** creates or replaces a text file. Use **fs_append_text** for audit-style output where existing content must remain. Add an explicit newline so entries do not merge.

```
fs_write_text("output/report.txt", "Batch: B-1001\nStatus: Released\n")?
fs_append_text("output/audit.log", "B-1001|Released|qa.user\n")?
```

#### 57.3 Safe error propagation

The ? operator returns the current error to the caller. Use it when the current function cannot add useful recovery. Use match when the function should translate, log, retry, or continue with a controlled fallback.

```
fn read_optional_notes(path: String) -> Result<String, String>
    match fs_read_text(path)
        Ok(text) => return Ok(text), Err(error) => return Ok("")
```

#### 57.4 Resource and data-safety rules

- Prefer UTF-8 text and document the expected line endings.

- Do not write secrets, access tokens, or passwords to reports or logs.

- Validate the destination before overwriting an existing file.

- For critical output, write a temporary file and then rename it atomically when the SDK facility is available.

- Include the path and operation in user-facing diagnostics, but avoid exposing sensitive directory details.

#### 57.5 Guided practice

- Create **lesson57_files.lumex**.

- Write a three-line batch report to **output/report.txt**.

- Append two audit entries to **output/audit.log**.

- Read the report back and verify the batch ID and status.

- Attempt to read a missing file and confirm that the error is handled without a crash.

#### 57.6 Minimum tests

- Writing and reading preserve the expected content.

- A second write replaces old content.

- Append retains old entries and adds the new line.

- A missing or inaccessible file returns Err.

- Blank output is handled according to the program requirement.

**Checkpoint:** When should a program append instead of overwrite, and why should critical writes use an atomic replacement strategy?

#### Lesson 57 Quiz and Answers

- **Q:** What operation replaces file content?  
  **A:** Write/overwrite.

- **Q:** What preserves old content?  
  **A:** Append.

- **Q:** Why handle file errors?  
  **A:** Files may be missing or inaccessible.

- **Q:** Should secrets be logged?  
  **A:** No.

- **Q:** Write and read a report.  
  **A:** Verify the saved and loaded content match.

### Lesson 58: Paths and Directories

**Goal:** Build portable paths and avoid hard-coded platform separators.

#### 58.1 Portable paths

Paths differ across operating systems. Build them with **path_join** rather than embedding separators such as / or \. Treat user-supplied path segments as untrusted input.

```
let source = path_join(["src", "main.lumex"])
let report = path_join(["output", "summary.json"])
```

#### 58.2 Create and inspect directories

Create the destination before writing files. **fs_mkdir** creates a directory, while **fs_list_dir** returns its entries. Check whether the runtime creates parent directories automatically; otherwise create each required level in order.

```
fs_mkdir("output")?
let entries = fs_list_dir("src")?
```

#### 58.3 Filter .lumex source files

Directory listings may include files, directories, hidden entries, and unsupported extensions. Normalize and validate each entry before processing it.

```
fn lumex_files(dir: String) -> Result<List<String>, String>
    let entries = fs_list_dir(dir)?
    let selected = List<String> {}
    for entry in entries
        if entry.ends_with(".lumex")
            selected = selected.append(path_join([dir, entry]))
    return Ok(selected)
```

#### 58.4 Path traversal protection

Reject absolute paths and parent traversal segments when a user may select a filename. Resolve all writes under an approved root, then verify the normalized destination still belongs to that root.

- Reject blank names, .. segments, control characters, and unexpected extensions.

- Do not concatenate an upload name directly into a server path.

- Keep temporary, input, output, and archive directories separate.

- Do not follow keywordic links for sensitive writes unless the behavior is explicitly required and validated.

#### 58.5 Guided practice

- Create **lesson58_paths.lumex**.

- Create an **output** directory.

- List entries under **src**.

- Return only files ending in **.lumex**.

- Build every returned path with **path_join**.

- Test rejection of **../secret.txt**.

#### 58.6 Minimum tests

- Nested paths are assembled without hard-coded separators.

- An empty directory returns an empty list.

- Non-.lumex entries are excluded.

- A missing directory returns a controlled error.

- Traversal and absolute-path attempts are rejected.

**Checkpoint:** Why is extension filtering alone insufficient to make a user-supplied path safe?

#### Lesson 58 Quiz and Answers

- **Q:** Why use path_join?  
  **A:** For portable separators.

- **Q:** What is path traversal?  
  **A:** Escaping an approved root using path segments.

- **Q:** Is extension checking enough?  
  **A:** No.

- **Q:** What should happen for a missing directory?  
  **A:** Return a controlled error.

- **Q:** List .lumex files safely.  
  **A:** Validate entries and build paths with path_join.

### Lesson 59: JSON Serialization

**Goal:** Convert typed data to JSON and validate external JSON before use.

#### 59.1 Typed JSON boundaries

JSON is an external text format, not a trusted object. Decode it into a defined record, validate business rules, and only then pass it to the application layer.

```
class Product
    code: String
    name: String
    unit_price: Float
    active: Bool
```

```
let product = Product { code: "ORS-10", name: "ORS Sachet", unit_price: 5.50, active: true }
let raw = json_encode(product)
```

#### 59.2 Decode and validate

**json_decode** should target a known type. Structural decoding checks field shape and type; domain validation checks required content, ranges, and allowed values.

```
fn parse_product(raw: String) -> Result<Product, String>
    let product = json_decode(raw, Product)?
    if product.code.trim() == ""
        return Err("product.code is required")
    if product.unit_price < 0.0
        return Err("unit_price must be non-negative")
    return Ok(product)
```

#### 59.3 Missing, unknown, and nullable fields

Define a clear compatibility policy. Required fields must fail predictably when absent. Optional values should use nullable `T?` according to the approved model. Decide whether unknown fields are rejected or ignored, then keep the behavior consistent across versions.

#### 59.4 Safe serialization rules

- Never serialize passwords, tokens, private keys, or unnecessary personal data.

- Use stable field names for data exchanged with other systems.

- Do not depend on object-field order.

- Use explicit version fields when contracts will evolve.

- Validate size and nesting depth before accepting untrusted JSON.

#### 59.5 Guided practice

- Create **lesson59_json.lumex**.

- Define Product and serialize a valid value.

- Decode the JSON back to Product.

- Reject a document with a missing code.

- Reject a string supplied where unit_price must be numeric.

- Add an optional description and verify backward compatibility.

#### 59.6 Minimum tests

- Valid Product round-trips without changing meaningful values.

- Missing required field fails.

- Wrong field type fails.

- Negative price fails domain validation.

- Escaped quotation marks and Unicode text are preserved.

- Sensitive fields are absent from serialized output.

**Checkpoint:** Why is successful JSON decoding not sufficient evidence that the data is acceptable for business use?

#### Lesson 59 Quiz and Answers

- **Q:** What does JSON encoding do?  
  **A:** Converts typed data to JSON text.

- **Q:** What does decoding do?  
  **A:** Parses JSON to a target type.

- **Q:** Is decoded data automatically valid?  
  **A:** No; apply domain validation.

- **Q:** Should secrets be serialized?  
  **A:** No.

- **Q:** Round-trip Product.  
  **A:** Encode, decode, and compare meaningful values.

### Lesson 60: CSV and Tabular Data

**Goal:** Parse headers, quoted fields, units, and malformed rows predictably.

#### 60.1 CSV is structured text

CSV cannot be parsed safely by splitting every line on a comma. Quoted fields may contain commas, quotation marks, and line breaks. Use **csv_parse** and **csv_stringify** so quoting rules stay consistent.

```
let csv_text = fs_read_text("input/results.csv")?
let rows = csv_parse(csv_text)?
```

#### 60.2 Define the import contract

For this tutorial the required columns are **sample_id**, **result**, and **unit**. Validate the header before processing rows. Reject duplicate required columns and report unexpected columns according to the project policy.

```
class SampleResult
    sample_id: String
    result: Float
    unit: String
```

#### 60.3 Row validation

Validate each row independently so one bad row does not conceal all valid data. Record the row number, field, rejected value, and reason.

```
fn validate_result(sample_id: String, result: Float, unit: String) -> Result<SampleResult, String>
    if sample_id.trim() == ""
        return Err("sample_id is required")
    if unit != "mg"
        return Err("unit must be mg")
    if Result< 0.0
        return Err("result must be non-negative")
    return Ok(SampleResult { sample_id: sample_id.trim(), result: result, unit: unit })
```

#### 60.4 Calculate only from accepted rows

Keep accepted and rejected rows separate. Calculate statistics from accepted values only and report the accepted count with the average so missing data is visible.

```
fn average(values: List<Float>) -> Result<Float, String>
    if values.length == 0
        return Err("no valid values")
    let total = 0.0
    for value in values
        total = total + value
    return Ok(total / values.length)
```

#### 60.5 Import controls

- Set maximum file size and row count.

- Detect or require the expected text encoding.

- Preserve the original file or its hash when traceability is required.

- Protect spreadsheet users against formula injection when exporting cells beginning with =, +, -, or @.

- Never silently convert incompatible units.

#### 60.6 Guided practice

- Create a CSV with five valid and three invalid rows.

- Parse the file and verify the required headers.

- Convert result text to Float and validate unit = mg.

- Write valid rows to **output/accepted.csv**.

- Write row-level reasons to **output/rejected.csv**.

- Calculate the average from accepted rows only.

#### 60.7 Minimum tests

- Quoted commas parse correctly.

- Blank sample ID, invalid number, negative result, and wrong unit are rejected.

- An empty valid set returns an error instead of dividing by zero.

- Exported rows can be parsed back.

- Accepted plus rejected row counts equal the imported data-row count.

**Checkpoint:** What evidence should an import summary provide so a user can reconcile every source row?

#### Lesson 60 Quiz and Answers

- **Q:** Why not split CSV only on commas?  
  **A:** Quoted fields may contain commas.

- **Q:** What should be checked first?  
  **A:** Required headers.

- **Q:** Which rows contribute to average?  
  **A:** Accepted valid rows.

- **Q:** What must rejection record?  
  **A:** Row, field/value, and reason.

- **Q:** Reconcile the import.  
  **A:** Accepted plus rejected equals total data rows.

### Lesson 61: Database Fundamentals

**Goal:** Connect, parameterize queries, use transactions, and map rows to typed records.

#### 61.1 Database responsibilities

A database provides durable storage, constraints, query operations, and transactions. Application code still owns input validation, authorization, error translation, and mapping between database rows and typed records.

```
class BatchRow
    id: Int
    batch_no: String
    product_code: String
    status: String
```

#### 61.2 Schema and constraints

Create a local test schema with a primary key, a unique batch number, required fields, and a controlled status. Database constraints are a second line of defense and should agree with application rules.

```
CREATE TABLE batches (id INTEGER PRIMARY KEY, batch_no TEXT NOT NULL UNIQUE, product_code TEXT NOT NULL, status TEXT NOT NULL);
```

#### 61.3 Parameterized operations

Never construct SQL by concatenating user input. Use placeholders and bound parameters for insert, update, delete, and selection criteria.

```
db_exec(db, "INSERT INTO batches (batch_no, product_code, status) VALUES (?, ?, ?)", [batch_no, product_code, "Draft"])?
```

```
let rows = db_query(db, "SELECT id, batch_no, product_code, status FROM batches WHERE status = ?", ["Draft"])?
```

#### 61.4 Transactions

Use a transaction when operations must succeed or fail together. Begin, perform the work, commit on complete success, and roll back on any error.

```
fn release_batch(db: Int, id: Int, actor: String) -> Result<Bool, String>
    db_begin(db)?
    match db_exec(db, "UPDATE batches SET status = ? WHERE id = ?", ["Released", id])
        Ok(_) =>
            db_exec(db, "INSERT INTO audit_log (batch_id, actor, action) VALUES (?, ?, ?)", [id, actor, "Released"])?
            db_commit(db)?
            return Ok(true)
        Err(error) =>
            db_rollback(db)?
            return Err(error)
```

#### 61.5 Mapping and lifecycle

- Select explicit columns instead of SELECT *.

- Map nullable columns to `T?` deliberately.

- Set sensible connection and query timeouts.

- Close or return connections according to the driver lifecycle.

- Use migrations to version schema changes.

- Do not place credentials directly in .lumex source files.

#### 61.6 Guided CRUD practice

- Create a local test database and the batches table.

- Insert two records with parameters.

- Read one record by batch number and map it to BatchRow.

- Update its status in a transaction.

- Delete a disposable test record.

- Attempt a duplicate batch number and capture the constraint error.

#### 61.7 Minimum tests

- Insert and typed read succeed.

- Duplicate batch number fails.

- Quotes in input do not change SQL structure.

- Transaction commits both status and audit entry.

- Forced audit failure rolls back the status change.

- Missing record is represented predictably.

**Checkpoint:** Which rules belong in application validation, which belong in database constraints, and why are both needed?

#### Lesson 61 Quiz and Answers

- **Q:** Why use database constraints?  
  **A:** To protect stored integrity.

- **Q:** Why use parameterized SQL?  
  **A:** To treat input as data and prevent injection.

- **Q:** What does a transaction provide?  
  **A:** All-or-nothing work.

- **Q:** Why avoid SELECT *?  
  **A:** Explicit columns are safer and clearer.

- **Q:** Test rollback.  
  **A:** Force failure and confirm no partial change remains.

### Lesson 62: HTTP Clients and APIs

**Goal:** Send requests, inspect status codes, parse responses, set timeouts, and handle retries responsibly.

#### 62.1 Build a bounded HTTP client

Create one configured client with a finite timeout. **http_client_new(3000)** creates a client with a 3000 ms timeout in the current SDK catalog. Centralize the base URL, headers, and safe retry policy.

```
let client = http_client_new(3000)
```

#### 62.2 Request and response workflow

- Validate the URL and request parameters.

- Send the request.

- Inspect the transport result.

- Check the HTTP status code.

- Apply a response-size limit.

- Decode JSON into a typed record.

- Validate the decoded domain data.

```
class ApiProduct
    code: String
    name: String
    active: Bool
```

```
fn fetch_product(client: Int, url: String) -> Result<ApiProduct, String>
    let response = http_get(client, url)?
    if response.status != 200
        return Err("unexpected HTTP status: " + response.status)
    let product = json_decode(response.body, ApiProduct)?
    if product.code.trim() == ""
        return Err("API returned blank product code")
    return Ok(product)
```

#### 62.3 Failure categories

- **Client error:** 4xx indicates an invalid, unauthorized, forbidden, or missing request.

- **Server error:** 5xx indicates failure in the remote service.

- **Transport error:** DNS, connection, TLS, or network failure prevented a valid response.

- **Timeout:** the operation exceeded its configured deadline.

- **Parse error:** a response arrived but did not satisfy the expected JSON structure.

- **Domain error:** the JSON decoded but contained unacceptable business values.

#### 62.4 Responsible retries

Retry only transient failures and only when the operation is safe to repeat. Use a small retry limit, increasing delay, random jitter, and a total deadline. Do not automatically retry authentication failures, validation failures, or non-idempotent writes without an idempotency design.

#### 62.5 Security controls

- Use HTTPS and validate certificates.

- Allow only approved hosts where server-side request forgery is a concern.

- Load tokens from protected configuration, not source code.

- Redact Authorization and cookie headers from logs.

- Limit redirect count and response size.

- Do not expose raw remote error bodies directly to end users.

#### 62.6 Guided practice

- Create **lesson62_http.lumex**.

- Call an approved test endpoint returning JSON.

- Map HTTP 200 to ApiProduct.

- Classify 400, 404, 500, timeout, malformed JSON, and invalid domain data.

- Retry one simulated transient GET failure with a strict limit.

- Verify that secrets are absent from logs.

#### 62.7 Minimum tests

- 200 with valid JSON succeeds.

- 4xx and 5xx remain distinguishable.

- Timeout returns a controlled error.

- Malformed JSON returns a parse error.

- Blank product code returns a domain error.

- A permanent failure is not retried indefinitely.

**Checkpoint:** Why is a successful HTTP status not sufficient evidence that an API response is safe to use?

#### Lesson 62 Quiz and Answers

- **Q:** Why set an HTTP timeout?  
  **A:** To bound waiting.

- **Q:** What does 4xx mean?  
  **A:** Client/request failure.

- **Q:** What does 5xx mean?  
  **A:** Remote server failure.

- **Q:** Should every failure be retried?  
  **A:** No.

- **Q:** Validate a 200 response.  
  **A:** Check size, decode structure, and validate domain data.

### Lesson 63: Module 9 Project

**Goal:** Import CSV data, validate it, store it, expose a JSON report, and write an audit log.

#### 63.1 Project scenario

Build a small batch-result pipeline. The application imports a CSV file, validates every row, stores accepted records in a local database, produces a JSON summary for an API consumer, and writes an append-only audit log.

#### 63.2 Required data model

```
class ImportedResult
    sample_id: String
    batch_no: String
    result: Float
    unit: String
    source_row: Int
```

```
class ImportSummary
    import_id: String
    total_rows: Int
    accepted_rows: Int
    rejected_rows: Int
    average_result: Float?
```

#### 63.3 Suggested project structure

module9_project/
  lumex.toml
  lib/main.lumex
  lib/import_csv.lumex
  lib/validation.lumex
  lib/repository.lumex
  lib/report_json.lumex
  lib/audit.lumex
  tests/
  input/
  output/

#### 63.4 Processing sequence

- Load configuration without embedding secrets.

- Build and validate the input path.

- Read the CSV with a file-size limit.

- Verify required headers.

- Parse and validate each row.

- Begin a database transaction.

- Insert accepted rows with parameterized statements.

- Insert rejection reasons or write a controlled rejection report.

- Commit only if the database phase succeeds completely.

- Calculate the summary from accepted rows.

- Serialize the summary with **json_encode**.

- Write the JSON report and append an audit event.

#### 63.5 Validation rules

- sample_id and batch_no are required after trimming.

- result must be numeric and non-negative.

- unit must equal the configured expected unit; no silent conversion.

- Duplicate sample_id within one import is rejected.

- Every rejected row records source_row and a specific reason.

- total_rows must equal accepted_rows plus rejected_rows.

#### 63.6 Transaction and failure design

Database inserts for one import form a single transaction. If any accepted-row insert fails, roll back the import and return a storage error. File and JSON output occur only after a successful commit. If report writing fails after commit, preserve the database state, log the report failure, and allow the report to be regenerated from the stored import.

#### 63.7 Audit record

Each run should append a compact record containing timestamp, import_id, source filename or approved identifier, total/accepted/rejected counts, outcome, and actor or process identity. Do not include tokens, passwords, or full sensitive payloads.

```
fs_append_text("output/import_audit.log", audit_line + "\n")?
```

#### 63.8 Command workflow

```
lumex fmt
lumex check
lumex test
lumex run lib/main.lumex -- input/results.csv
```

Adjust command arguments only to the installed Lumex SDK release and keep the final workflow documented in README.md.

#### 63.9 Minimum automated tests

- Valid CSV imports all rows and produces correct JSON counts and average.

- Mixed CSV accepts valid rows and records every invalid row with a reason.

- Missing required header rejects the import before database writes.

- Duplicate sample ID is rejected deterministically.

- Parameterized SQL safely handles quotation marks in text.

- Forced database failure rolls back the complete import.

- Report-write failure can be recovered by regeneration.

- Audit output contains no configured secret.

#### 63.10 Acceptance criteria

- The project uses only **.lumex** source files and approved **fn** declarations.

- Formatting, static checks, and all tests pass.

- No hard-coded password, token, connection string, or environment-specific separator exists.

- Every input row is reconciled as accepted or rejected.

- Database writes are parameterized and transaction-controlled.

- The JSON report matches the defined schema and stored data.

- Error messages distinguish input, validation, storage, serialization, and file-output failures.

- README.md explains setup, sample input, commands, outputs, and recovery steps.

#### 63.11 Extension challenge

Expose the stored ImportSummary through a small HTTP endpoint, add pagination for rejected rows, and require an idempotency key so the same source import cannot be committed twice.

**Completion checkpoint:** Demonstrate one fully valid import, one mixed import, and one forced rollback. Explain how the design prevents partial database state, silent row loss, path traversal, SQL injection, secret leakage, and unbounded retry behavior.

#### Lesson 63 Quiz and Answers

- **Q:** What does the pipeline import?  
  **A:** Validated batch-result CSV data.

- **Q:** What keeps database writes atomic?  
  **A:** A transaction.

- **Q:** What reconciles the import?  
  **A:** Total equals accepted plus rejected.

- **Q:** What output is serialized?  
  **A:** The typed import summary.

- **Q:** Demonstrate recovery.  
  **A:** Force a failure and prove rollback or report regeneration.

## Module 10: Concurrency, Performance, and Safety (Lessons 64-70)

### Lesson 64: Tasks and Async Functions

#### Learning objectives

By the end of this lesson, you can explain the difference between concurrency and parallelism, declare an asynchronous function, start independent work with **spawn**, wait for a task with **await**, and avoid accidentally serializing independent operations.

#### Concept

An asynchronous function may pause while it waits for I/O, a timer, or another task. During that wait, the runtime can schedule other ready work. Use async work for operations that spend time waiting. Do not treat async as an automatic speed-up for CPU-bound loops; those need measured parallel execution or a worker pool.

#### Worked example: sequential versus concurrent fetch

```
pub async fn fetch_customer(id: Int) : Map<String, String>
    return await http_get_json("/customers/" + str(id))
pub async fn fetch_orders(id: Int) : List<Map<String, String>>
    return await http_get_json("/orders?customer=" + str(id))
pub async fn load_dashboard(id: Int) : Map<String, String>
    let customer_task = spawn fetch_customer(id)
    let orders_task = spawn fetch_orders(id)
    let customer = await customer_task
    let orders = await orders_task
    return { "customer": customer, "orders": orders }
```

The two requests are independent, so both are started before either is awaited. If each request takes about 500 ms, sequential execution takes roughly 1,000 ms plus overhead, while concurrent execution should approach the slower single request. Actual results depend on network, server, and runtime scheduling.

#### Step-by-step practice

- Create **lesson64_async.lumex** and implement two async functions that each wait on an independent I/O operation or timer.

- Record a monotonic start time, await the first operation and then the second, and record the sequential duration.

- Start both operations with **spawn**, await both handles, and record the concurrent duration.

- Verify that both versions return the same values. Performance is not acceptable if correctness changes.

- Repeat at least five times and compare the median rather than relying on one run.

#### Common mistakes

- Spawning a task and immediately awaiting it before starting the next task, which makes the workflow sequential again.

- Launching unbounded tasks from a large collection. Use bounded concurrency or a worker pool.

- Ignoring task errors. Every started task needs an ownership, observation, or cancellation policy.

- Using wall-clock time for performance measurement. Prefer a monotonic clock.

#### Exercise

Extend the example to fetch customer, orders, and account status. Start all independent work together, propagate one clear error if any task fails, and log the elapsed time. Then introduce a dependency in which order details can be fetched only after order IDs are available, and explain why that part must remain sequential.

#### Completion checkpoint

You can show equivalent sequential and concurrent outputs, explain the timing difference, identify which operations are independent, and demonstrate that every spawned handle is awaited, cancelled, or otherwise explicitly managed.

#### Lesson 64 Quiz and Answers

- **Q:** What is async useful for?  
  **A:** Work that spends time waiting.

- **Q:** What starts independent work?  
  **A:** spawn.

- **Q:** What waits for its result?  
  **A:** await.

- **Q:** Why bound task count?  
  **A:** To control resources.

- **Q:** Compare sequential and concurrent runs.  
  **A:** Verify equal output and compare median time.

### Lesson 65: Channels and Message Passing

#### Learning objectives

By the end of this lesson, you can create a bounded channel, separate producers from consumers, close a channel deliberately, preserve deterministic result ordering, and explain how message passing reduces shared-state risk.

#### Concept

A channel is a typed queue used to transfer ownership of work or data between concurrent tasks. A bounded channel also provides backpressure: when producers run faster than consumers, sending pauses instead of allowing memory use to grow without limit.

#### Worked example: bounded worker pipeline

```
pub fn worker(jobs: chan, results: chan) : Void
    while true
        let job = chan_recv(jobs)
        if job == none
            break
        let value = process_file(job.path)
        chan_send(results, { "index": job.index, "value": value })
pub async fn run_jobs(paths: List<String>) : List<Map<String, String>>
    let jobs = chan_new(8)
    let results = chan_new(8)
    let w1 = spawn worker(jobs, results)
    let w2 = spawn worker(jobs, results)
    for i in range(0, len(paths))
        chan_send(jobs, { "index": i, "path": paths[i] })
    chan_close(jobs)
    let output: List<Map<String, String>> = []
    for i in range(0, len(paths))
        output.push(chan_recv(results))
    await w1
    await w2
    return sort_by(output, "index")
```

Workers may finish in a different order from submission. Attaching an index to each job makes the final output deterministic without forcing workers to run sequentially.

#### Step-by-step practice

- Create **lesson65_channels.lumex** with a small list of numbered jobs.

- Create a bounded jobs channel and results channel. Start two workers before sending work.

- Send all jobs, close the jobs channel, collect exactly one result per input, and await both workers.

- Sort or place results by input index and verify that repeated runs produce the same final order.

- Reduce channel capacity to observe backpressure, then explain why bounded buffering is safer than unlimited buffering.

#### Failure handling

Define what a worker sends when processing fails. A useful result message contains the job index, success status, value, and structured error. Do not silently drop failed jobs, and do not leave receivers waiting forever because a producer exited without closing or reporting failure.

#### Common mistakes

- Using an unbounded queue for a potentially unlimited input stream.

- Closing the channel while other producers may still send.

- Assuming receive order equals input order when multiple workers are active.

- Waiting for workers before draining a small result channel, creating a deadlock.

#### Exercise and checkpoint

Add a third worker, inject one failing job, and return a deterministic list containing both successful and failed results. The lesson is complete when the program terminates on every run, uses bounded channels, reports all jobs exactly once, and contains a documented channel-ownership and closure rule.

#### Lesson 65 Quiz and Answers

- **Q:** What does a channel transfer?  
  **A:** Typed messages/work.

- **Q:** What is backpressure?  
  **A:** Producers pause when bounded capacity is full.

- **Q:** Who should close a channel?  
  **A:** The documented owning producer/coordinator.

- **Q:** Are worker results ordered automatically?  
  **A:** Not necessarily.

- **Q:** Preserve order.  
  **A:** Attach indexes and reorder the results.

### Lesson 66: Shared State and Synchronization

#### Learning objectives

By the end of this lesson, you can reproduce a data race, protect a shared invariant, keep a critical section small, and decide when message passing or atomic operations are preferable to a mutex.

#### Concept

A race occurs when the result depends on the timing of unsynchronized operations. The expression **counter = counter + 1** is a read-modify-write sequence, not one indivisible action. Two tasks can read the same old value and overwrite each other.

#### Unsafe example

```
let counter: Int = 0
pub fn increment_many(times: Int) : Void
    for i in range(0, times)
        counter = counter + 1
```

Running this function concurrently may produce a value below the expected total. The fact that it sometimes passes does not make it safe.

#### Protected update

```
let counter_lock = mutex_new(0)
pub fn increment_safe(times: Int) : Void
    for i in range(0, times)
        let guard = mutex_lock(counter_lock)
        guard.value = guard.value + 1
        mutex_unlock(guard)
```

The protected state and its invariant must be clearly defined. Avoid network calls, file I/O, logging, or expensive computation while holding the lock because they increase contention and can cause deadlocks.

#### Step-by-step practice

- Create **lesson66_shared_state.lumex**. Start four tasks that each perform 25,000 increments.

- Run the unsafe version repeatedly and record any incorrect totals.

- Protect the update, confirm the expected total of 100,000, and measure elapsed time.

- Move all independent computation outside the critical section and measure again.

- Implement a message-passing version in which workers send partial totals to one owner task. Compare clarity and performance.

#### Choosing a synchronization strategy

- Use ownership and message passing when one task can own the mutable state.

- Use an atomic primitive for a simple supported scalar update.

- Use a mutex for a compound invariant involving multiple values.

- Use immutable snapshots for read-heavy data that changes infrequently.

#### Deadlock prevention

If more than one lock is required, define and follow one global acquisition order. Never wait for another task while holding a lock. Ensure every error path releases the guard.

#### Completion checkpoint

Demonstrate the race, the corrected result, and a timing comparison. Explain exactly what state is protected, what invariant the lock preserves, and why the critical section contains no slow operations.

#### Lesson 66 Quiz and Answers

- **Q:** What is a data race?  
  **A:** Timing-dependent unsynchronized access.

- **Q:** What protects a compound invariant?  
  **A:** A mutex/lock.

- **Q:** Should slow I/O occur under a lock?  
  **A:** No.

- **Q:** How are deadlocks reduced?  
  **A:** Use one lock order and avoid waiting while locked.

- **Q:** Demonstrate correction.  
  **A:** Reproduce the race, protect it, and verify the exact total.

### Lesson 67: Cancellation and Timeouts

#### Learning objectives

By the end of this lesson, you can apply cooperative cancellation, enforce a deadline, distinguish cancellation from failure, and design cleanup so that interrupted work leaves no partial committed state.

#### Concept

Cancellation is a request, not forced termination. Long-running work must periodically reach safe checkpoints, observe the cancellation signal, stop accepting new work, and release resources. A timeout is one policy for issuing cancellation when a deadline expires.

#### Worked example: cancellable import

> **Extension note:** `atomic tx` and `insert` are transaction extensions. Compiler-core code uses the explicit storage and transaction helpers from Module 9.

```
pub async fn import_rows(rows: List<Map<String, String>>, cancel_token: Map<String, Bool>) : Map<String, String>
    let staged: List<Map<String, String>> = []
    for row in rows
        if cancel_token["cancelled"] ?? false
            return { "status": "cancelled", "processed": len(staged) }
        staged.push(validate_and_transform(row))
    atomic tx
        for item in staged
            insert item into ImportRow
    return { "status": "completed", "processed": len(staged) }
```

This design stages validated data outside the transaction and commits only after the operation is still eligible to finish. If cancellation occurs during preparation, no partial database state is published.

#### Timeout controller

```
let job = spawn import_rows(rows, cancel_token)
let deadline = timeout_new(5000)
if await deadline
    cancel_token.cancel()
    task_cancel(job)
let result = await job
```

Use the exact timeout and cancellation API provided by the current Lumex SDK. The essential design rule is that cancellation is propagated to the task, observed cooperatively, and followed by an awaited termination and cleanup path.

#### Step-by-step practice

- Create **lesson67_cancellation.lumex** and process at least 1,000 simulated rows.

- Add a cancellation check at a safe interval. Avoid checking so rarely that shutdown is slow or so frequently that overhead dominates.

- Add a finite timeout and log whether the result completed, failed, or was cancelled.

- Inject cancellation during validation, during file reading, and immediately before commit.

- Verify that files close, tasks terminate, channels close, and the database contains either the complete intended commit or no commit.

#### Common mistakes

- Treating cancellation as an ordinary error and retrying it automatically.

- Returning before child tasks are cancelled and awaited.

- Committing each row independently when the requirement is all-or-nothing.

- Using a timeout without recording which deadline expired.

#### Completion checkpoint

Demonstrate normal completion, explicit user cancellation, and timeout cancellation. For each case, show the final row count, open-resource count, and task status. Explain the atomicity boundary and why no partially committed import remains.

#### Lesson 67 Quiz and Answers

- **Q:** Is cancellation forced termination?  
  **A:** No, it is cooperative.

- **Q:** What issues cancellation after time?  
  **A:** A timeout/deadline policy.

- **Q:** Should child tasks be awaited?  
  **A:** Yes.

- **Q:** Why stage before commit?  
  **A:** To avoid partial published state.

- **Q:** Test cancellation.  
  **A:** Cancel at several points and verify cleanup and atomicity.

### Lesson 68: Profiling

#### Learning objectives

By the end of this lesson, you can establish a repeatable baseline, distinguish CPU, allocation, lock, and I/O bottlenecks, interpret a trace without guessing, and verify that an optimization improves the target metric without breaking correctness.

#### Measure before changing code

Choose one representative workload and one primary metric. Record input size, build mode, target hardware, warm-up method, run count, and environmental conditions. Compare medians and a high percentile such as p95 when latency matters. A single fastest run is not a reliable benchmark.

#### Instrumentation example

```
pub fn build_index(rows: List<Map<String, String>>) : Map<String, String>
    let started = time_monotonic_ms()
    trace_span_begin("build_index")
    let index = group_and_sort(rows)
    trace_span_end("build_index")
    let elapsed = time_monotonic_ms() - started
    log_info("build_index_ms=" + str(elapsed))
    return index
```

#### Profiling workflow

- Create **lesson68_profiling.lumex** with a slow collection pipeline over a fixed input dataset.

- Run a release build after warm-up and record at least five timings, peak memory, allocation count if available, and bytes read or written.

- Capture a CPU profile or trace. Identify the hottest function and confirm that it belongs to the measured operation.

- Form one hypothesis, such as repeated sorting, avoidable string conversion, excessive allocation, lock contention, or many small I/O operations.

- Make one focused change. Re-run the same workload and compare both performance and output hashes.

- Keep the change only when the improvement is repeatable and the code remains maintainable.

#### Worked optimization

Suppose the baseline repeatedly scans a list to find a customer for each order, producing approximately O(n x m) work. Build a map keyed by customer ID once, then perform near-constant-time lookups. Report the input size and measured before-and-after medians rather than claiming a universal percentage.

#### Common mistakes

- Profiling a debug build and applying the result to release performance.

- Changing several things at once, making cause and effect unclear.

- Optimizing a rare path while the dominant cost is I/O or waiting.

- Removing safety checks without proving an equivalent guard exists.

- Comparing runs with different datasets, caches, or machine load.

#### Performance record

For each experiment, document the hypothesis, baseline median and p95, peak memory, change made, improved values, percentage difference, correctness check, and decision to keep or reject the change.

#### Completion checkpoint

Submit the profile or trace, a short bottleneck explanation, the smallest justified code change, and repeatable before-and-after results. The output must match the baseline exactly unless a behavioral change was explicitly intended and tested.

#### Lesson 68 Quiz and Answers

- **Q:** What comes before optimization?  
  **A:** Measurement.

- **Q:** Why use a fixed workload?  
  **A:** For a fair comparison.

- **Q:** Why use a monotonic clock?  
  **A:** It is suitable for elapsed time.

- **Q:** How many changes per experiment?  
  **A:** One focused change.

- **Q:** Prove improvement.  
  **A:** Compare repeatable medians and verify identical output.

### Lesson 69: Memory and Resource Safety

#### Learning objectives

By the end of this lesson, you can explain ownership and borrowing boundaries, reduce accidental retention, use deterministic cleanup, work safely with arenas, and verify that failure paths release files, sockets, locks, channels, and task handles.

#### Ownership model

Every resource needs one clear owner responsible for its lifetime. Borrow data when a function only needs temporary access. Transfer ownership only when the receiving component becomes responsible for cleanup. Avoid returning references to temporary or reset storage.

#### Resource-safe file processing

```
pub fn checksum_file(path: String) : String
    let file = file_open(path, "read")
    try
        let bytes = file_read_all(file)
        return sha256(bytes)
    finally
        file_close(file)
```

The cleanup path must run after success, validation failure, cancellation, and unexpected error. Use the current Lumex SDK's scope or cleanup construct where its exact syntax differs.

#### Arena-based batch processing

```
pub fn process_batch(paths: List<String>) : List<Map<String, String>>
    let arena = arena_new(65536)
    let output: List<Map<String, String>> = []
    try
        for path in paths
            let scratch = arena_alloc(arena, 4096)
            output.push(parse_summary(path, scratch))
            arena_reset(arena)
        return output
    finally
        arena_reset(arena)
```

Do not store a reference to arena memory in **output** if the arena is reset before the result is used. Copy only the durable summary values that must survive.

#### Step-by-step practice

- Create **lesson69_resource_safety.lumex** and process a large set of files.

- Record peak memory before refactoring. Identify collections, buffers, caches, closures, or task results retained longer than necessary.

- Process incrementally, keep only the required summary, and reuse bounded scratch storage.

- Inject failures after open, after partial read, during parse, and before return.

- Verify that open-handle count returns to baseline and peak memory remains bounded as input count increases.

#### Safety rules

- Do not use a value after its ownership has moved.

- Do not return a borrow that outlives its owner.

- Do not retain a lock guard across await or slow I/O.

- Do not reset an arena while live references still point into it.

- Do not detach a task that still owns a file, socket, or channel without an explicit lifetime policy.

#### Completion checkpoint

Provide normal and injected-failure runs showing deterministic cleanup, no use-after-release behavior, and bounded peak memory. Explain the owner and lifetime of every resource created by the exercise.

#### Lesson 69 Quiz and Answers

- **Q:** Who cleans a resource?  
  **A:** Its clear owner.

- **Q:** What must cleanup cover?  
  **A:** Success, error, and cancellation.

- **Q:** What is unsafe after an arena reset?  
  **A:** References into that arena.

- **Q:** Should a lock guard cross await?  
  **A:** No.

- **Q:** Inject failures.  
  **A:** Verify handles return to baseline and memory remains bounded.

### Lesson 70: Module 10 Project

#### Project objective

Build a production-style, bounded concurrent file processor that discovers input files, validates paths, processes files through a fixed worker pool, preserves deterministic output, supports cancellation and timeouts, records performance measurements, and releases every resource on success or failure.

#### Required behavior

- Accept an input directory, output file, worker count, queue capacity, and timeout.

- Reject path traversal, unsupported file types, duplicate inputs, and unreadable files.

- Use a bounded jobs channel and a fixed number of workers. Do not start one task per file.

- Attach a stable sequence number to each job and write final results in deterministic input order.

- Return a structured result for every accepted input: success with summary data, or failure with code, message, and source path.

- On cancellation or timeout, stop accepting new work, signal workers, await termination, release resources, and avoid publishing an incomplete final report as successful.

- Measure total elapsed time, files per second, peak memory if available, failure count, and cancellation latency.

#### Recommended architecture

```
pub async fn run_processor(cfg: Config) : RunSummary
    let inputs = discover_and_validate(cfg.input_dir)
    let jobs = chan_new(cfg.queue_capacity)
    let results = chan_new(cfg.queue_capacity)
    let cancel_token = cancellation_new()
    let workers = start_workers(cfg.worker_count, jobs, results, cancel_token)
    let producer = spawn enqueue_jobs(inputs, jobs, cancel_token)
    let collector = spawn collect_results(len(inputs), results, cancel_token)
    let timer = spawn enforce_timeout(cfg.timeout_ms, cancel_token)
    await producer
    let ordered = await collector
    cancel_token.cancel()
    await timer
    await_all(workers)
    return write_atomic_report(cfg.output_file, ordered)
```

Treat this as architecture-oriented pseudocode and align helper names with the current Lumex SDK catalog. The required design properties are bounded concurrency, explicit ownership, deterministic ordering, cooperative cancellation, and atomic publication.

#### Implementation stages

- **Baseline:** Build a correct sequential processor and retain its output as the reference result.

- **Pipeline:** Add a producer, bounded jobs channel, fixed worker pool, and result collector.

- **Determinism:** Preserve each input index and sort or place results by index before output.

- **Safety:** Add path validation, output-to-temporary-file behavior, and atomic rename only after successful completion.

- **Cancellation:** Add user cancellation and a finite time budget. Ensure all children terminate.

- **Measurement:** Compare sequential and concurrent medians using the same fixed dataset and release build.

- **Verification:** Run unit, integration, stress, failure-injection, and timeout tests.

#### Minimum test matrix

| Test | Expected result |
| --- | --- |
| Empty directory | Successful empty summary; no hang. |
| Mixed valid and invalid files | One structured result per accepted input; failures visible. |
| Repeated runs | Byte-for-byte deterministic output for the same inputs. |
| Queue capacity of one | Backpressure without deadlock. |
| Forced worker error | Error reported; other resources close correctly. |
| Timeout during processing | Prompt cancellation; no final success report. |
| Large input set | Peak memory remains bounded relative to queue and worker limits. |

#### Performance report

Record dataset size and total bytes, worker count, queue capacity, sequential median, concurrent median, throughput, p95 file latency if available, peak memory, cancellation latency, and output hash. Explain any regression or point of diminishing returns. More workers may reduce performance when storage, CPU, or lock contention becomes the bottleneck.

#### Definition of done

The project formats cleanly, compiles without warnings, passes all tests, produces deterministic results, contains no unbounded task or queue creation, leaves no open resources after injected failures, cancels within the documented target, and includes a short README describing architecture, ownership, error policy, benchmark method, and known limitations.

#### Lesson 70 Quiz and Answers

- **Q:** Why use a fixed worker pool?  
  **A:** To bound concurrency.

- **Q:** Why use a bounded queue?  
  **A:** For backpressure and bounded memory.

- **Q:** How is output deterministic?  
  **A:** Preserve an input index and reorder results.

- **Q:** What happens on timeout?  
  **A:** Cancel, await cleanup, and do not publish false success.

- **Q:** Prove readiness.  
  **A:** Pass functionality, stress, failure, timeout, and resource tests.

## Module 11: UI, Services, and Multi-Platform Applications (Lessons 71-77)

### Lesson 71: Widget Fundamentals

**Learning objectives.** Build interfaces from small, composable widgets; pass immutable properties into widgets; keep rendering deterministic; and distinguish presentation widgets from stateful screen controllers.

#### 1. Think in widget trees

A Lumex screen is a tree. Container widgets arrange children, input widgets collect values, action widgets raise events, and display widgets render results. Keep each widget responsible for one visible purpose. A screen that mixes validation, networking, data conversion, and rendering in one function becomes difficult to test and reuse.

#### 2. Properties and composition

Properties are inputs supplied by a parent. Prefer explicit properties such as title, value, enabled, and on_submit instead of reading global variables. If identical properties and state produce different output, the widget contains a hidden dependency.

**Illustrative Lumex logic:** public fn greeting(name: string) : string { let clean = trim(name) if clean == "" { return "Enter your name" } return "Hello, " + clean }

#### 3. Stateless and stateful responsibilities

Use a stateless widget when output can be derived entirely from properties. Place evolving values such as entered text, selected item, loading status, and validation messages in a state owner above the smallest set of widgets that need them. Do not copy the same state into multiple children.

#### 4. Build the first screen

- Create lesson71_widgets.lumex.

- Add a vertical root container with a title, text input, primary button, and result label.

- Bind the input value to screen state and pass the current value into the pure greeting function.

- Disable the button when the trimmed input is empty.

- Render validation and result text in dedicated widgets rather than modifying the input widget directly.

#### 5. Accessibility and consistency

Give every input a visible label, maintain logical focus order, expose meaningful control names, use sufficient contrast, and ensure the button can be activated without a pointer. Use shared spacing and typography tokens rather than one-off values.

#### 6. Testing

Unit-test the greeting and validation functions with empty, whitespace-only, normal, Unicode, and long inputs. Add a widget test that enters a name, activates the button, and confirms that only the result label changes.

#### Common mistakes

- Performing network or file operations during rendering.

- Mutating properties received from the parent.

- Using one large widget instead of named components.

- Hard-coding colors, spacing, strings, or platform assumptions.

#### Definition of done

The screen has clear structure, predictable output, accessible labels, no hidden global dependency, and passing logic and widget tests.

**Practice:** Create a screen with title, text input, button, and result label.

#### Lesson 71 Quiz and Answers

- **Q:** What is a widget tree?  
  **A:** Nested UI components.

- **Q:** What are properties?  
  **A:** Inputs from a parent.

- **Q:** When is a widget stateless?  
  **A:** Output depends only on properties.

- **Q:** Should rendering perform network calls?  
  **A:** No.

- **Q:** Build a greeting screen.  
  **A:** Use labeled input, action, result, and accessible behavior.

### Lesson 72: State and Events

**Learning objectives.** Model UI state explicitly, process events through small handlers, prevent stale or duplicate updates, and keep business rules testable outside the view layer.

#### 1. State is a model, not scattered variables

Define one screen-state model containing the values required to render the screen, for example input_text, result_text, validation_error, is_submitting, and request_id. Derive values such as can_submit from this model instead of storing a second copy.

#### 2. Events describe what happened

Use events such as NameChanged, SubmitPressed, RequestSucceeded, and RequestFailed. An event handler should validate the event, calculate the next state, and request side effects through a service boundary. Rendering should read state but not secretly change it.

**Illustrative reducer:** public fn can_submit(input: string, busy: bool) : bool { return trim(input) != "" and not busy }

#### 3. Safe submission flow

- On text change, update input_text and clear only errors made obsolete by the edit.

- On submit, reject an empty value and focus the invalid field.

- If valid, set is_submitting to true and disable repeated submission.

- Attach a request identifier to asynchronous work.

- Apply a response only if its identifier still matches the active request.

- Always clear the busy state on success, failure, timeout, or cancellation.

#### 4. Side-effect boundaries

Do not write files, call services, or navigate from a pure state transition. Return an effect request or call an injected service from the controller. This separation lets tests verify state transitions without real networking.

#### 5. Error states

Distinguish validation errors, temporary service failures, authorization failures, cancellations, and unexpected defects. Preserve user input after recoverable failures and provide a safe retry path. Never expose stack traces or secrets in a user-facing message.

#### 6. Practice implementation

Create lesson72_state_events.lumex. Add the Lesson 71 screen, then implement the state model and event handlers. Simulate a delayed request, press the button twice, and prove that only one result is applied.

#### Minimum tests

- Whitespace input cannot submit.

- Valid input enters and exits the busy state.

- A second press while busy starts no duplicate request.

- A stale response does not overwrite a newer value.

- Failure preserves input and displays a recoverable message.

#### Definition of done

Every visible state has an explicit source, event processing is deterministic, side effects are isolated, and each required transition is covered by a test.

**Practice:** Validate an input on button press and update only the affected view.

#### Lesson 72 Quiz and Answers

- **Q:** What should UI state contain?  
  **A:** Values required to render the screen.

- **Q:** What is an event?  
  **A:** A description of what happened.

- **Q:** Why use request IDs?  
  **A:** To reject stale responses.

- **Q:** Why disable duplicate submit?  
  **A:** To prevent repeated operations.

- **Q:** Test failure.  
  **A:** Preserve input and exit the busy state with a safe message.

### Lesson 73: Layout and Responsive Design

**Learning objectives.** Create layouts that adapt to available space, text scale, input method, safe areas, and orientation without maintaining separate business logic for each device.

#### 1. Design from constraints

Responsive design should react to the space supplied by the parent, not to a guessed device model. Define documented breakpoints only where the content needs a different arrangement. A practical starting rule is one column below 720 logical pixels and two columns at or above 720, then validate using the actual Lumex targets.

#### 2. Flexible structure

Use flexible rows, columns, wrapping groups, and bounded scroll regions. Avoid fixed widths for text-heavy controls. Set sensible minimum and maximum content widths so a form remains usable on a phone and does not become excessively wide on a desktop.

#### 3. Adaptive composition

Keep the data and event model shared while changing composition. For a narrow layout, place form and result panels vertically. For a wide layout, place them side by side. Do not duplicate validation or network logic in each branch.

**Illustrative rule:** public fn use_two_columns(width: number) : bool { return width >= 720 }

#### 4. Accessibility stress tests

Test at increased text scale, keyboard-only navigation, high contrast, screen-reader labels, and reduced-motion settings. Text must wrap rather than clip. Controls must remain reachable when an on-screen keyboard or system inset reduces the viewport.

#### 5. Practice implementation

- Create lesson73_responsive.lumex from the prior screen.

- Add a layout decision based on available width.

- Use one column below the chosen breakpoint and two columns above it.

- Constrain the form to a readable maximum width.

- Add scrolling for content growth without nesting multiple uncontrolled scroll regions.

- Test portrait, landscape, tablet, desktop, and 200 percent text scaling.

#### Failure modes

- Choosing layout from platform name instead of constraints.

- Fixed heights that clip validation messages.

- Horizontal scrolling caused by long strings.

- Focus order that no longer matches the visual order.

- Tap targets that become too small in dense layouts.

#### Definition of done

No required content clips or overlaps in the test matrix, the same state model drives all layouts, and focus and reading order remain logical.

**Practice:** Build a layout that changes from one column to two at a defined width.

#### Lesson 73 Quiz and Answers

- **Q:** What should responsive layout use?  
  **A:** Available constraints.

- **Q:** Why avoid device-name rules?  
  **A:** Space and accessibility settings vary.

- **Q:** What must enlarged text do?  
  **A:** Wrap without clipping.

- **Q:** Should business logic be duplicated by layout?  
  **A:** No.

- **Q:** Test the layout.  
  **A:** Check narrow, wide, orientation, keyboard, and text-scale cases.

### Lesson 74: Navigation and Forms

**Learning objectives.** Define routes and navigation arguments, retain form state safely, validate fields and the whole form, and make save operations resistant to duplicate submission.

#### 1. Route design

Give each destination a stable route identity and a minimal argument contract. Pass a record identifier to a detail screen rather than an entire mutable record. Load the current record through the application service, and handle missing or unauthorized records explicitly.

#### 2. List, detail, and edit flow

The list screen owns filtering and selection. The detail screen displays a read model. The edit screen owns a draft that is separate from the saved entity. Cancel discards the draft; save validates and submits it. After success, return an explicit result so the previous screen can refresh only when required.

#### 3. Validation layers

Field validation checks local rules such as required values, length, format, and range. Form validation checks relationships between fields. Service validation enforces authoritative business and security rules. Client validation improves user experience but never replaces server-side validation.

**Illustrative validator:** public fn validate_code(code: string) : string { let value = trim(code) if value == "" { return "Code is required" } if length(value) > 20 { return "Code must be 20 characters or fewer" } return "" }

#### 4. Submission safety

Disable save while a request is active, use an idempotency key when the backend supports it, and reject a second response for an obsolete request. Warn before leaving only when the current draft differs from its loaded baseline.

#### 5. Practice implementation

- Create list, detail, and edit routes.

- Open detail by record identifier.

- Create a draft on entry to edit.

- Show field errors beside controls and a form summary for accessibility.

- Implement cancel, save, timeout, conflict, and not-found paths.

- Preserve the draft during a recoverable service failure.

#### Tests

- Invalid route data shows a controlled error.

- Cancel leaves the saved entity unchanged.

- Dirty-form navigation requests confirmation.

- Double activation creates only one save request.

- A successful save refreshes list and detail data.

- A conflict offers reload or review rather than silently overwriting.

#### Definition of done

Navigation is deterministic, drafts are isolated, validation is layered, duplicate submission is controlled, and all exit paths preserve or discard data intentionally.

**Practice:** Create list, detail, and edit screens with cancel and save paths.

#### Lesson 74 Quiz and Answers

- **Q:** What should a route pass?  
  **A:** Minimal stable arguments such as an ID.

- **Q:** What is a draft?  
  **A:** Editable data separate from saved state.

- **Q:** Where is authoritative validation?  
  **A:** The service/server boundary.

- **Q:** What should cancel do?  
  **A:** Discard the draft intentionally.

- **Q:** Test conflict.  
  **A:** Offer reload/review instead of silent overwrite.

### Lesson 75: Backend Services

**Learning objectives.** Design backend endpoints with explicit contracts, layered validation, authentication and authorization boundaries, structured errors, and testable service logic.

#### 1. Define the contract first

For each endpoint, document method, route, request fields, response fields, status outcomes, authentication requirement, authorization rule, and idempotency behavior. Use stable external data-transfer models instead of exposing database records directly.

#### 2. Request pipeline

- Parse the request and reject malformed input.

- Authenticate the caller.

- Authorize the requested action and resource.

- Validate field and business rules.

- Call an application service.

- Persist through a repository or transaction boundary.

- Map the result to a structured response.

- Record safe operational telemetry.

#### 3. Domain-oriented service logic

Keep route handlers thin. A create handler should translate the request into a command, call the service, and map known outcomes. Business rules belong in reusable functions or application services.

**Illustrative rule:** public fn normalize_record_name(name: string) : string { let value = trim(name) if value == "" { fail("name_required") } return value }

#### 4. Error model

Return a stable machine code, a safe human message, a correlation identifier, and optional field errors. Distinguish invalid input, unauthenticated, forbidden, not found, conflict, rate limited, and unexpected failure. Do not return stack traces, SQL text, secrets, or internal file paths.

#### 5. Create and read tutorial

Create lesson75_service.lumex. Implement a create operation and a read-by-id operation for a simple record. Validate name and identifier, enforce an ownership or role rule, use parameterized persistence, and return a conflict for a duplicate key. Keep transport, service, and repository modules separate.

#### 6. Test matrix

- Valid creation returns the documented representation.

- Malformed and semantically invalid requests are distinguished.

- Unauthenticated and unauthorized callers receive different safe results.

- Duplicate creation follows the documented idempotency or conflict rule.

- Unknown identifiers return not found without leaking existence across authorization boundaries.

- Injected repository failure returns a controlled server error with a correlation ID.

#### Definition of done

The endpoint contract is documented, handlers are thin, authorization is enforced server-side, persistence is parameterized, errors are stable and safe, and integration tests cover every outcome.

**Practice:** Implement create and read endpoints for a simple record.

#### Lesson 75 Quiz and Answers

- **Q:** What should be defined before an endpoint?  
  **A:** Its contract.

- **Q:** Authentication versus authorization?  
  **A:** Identity versus permission.

- **Q:** Where do business rules belong?  
  **A:** Application/domain services.

- **Q:** Should errors expose stack traces?  
  **A:** No.

- **Q:** Test create and read.  
  **A:** Cover valid, invalid, unauthorized, duplicate, missing, and repository failure.

### Lesson 76: Platform Builds

**Learning objectives.** Produce repeatable platform builds, isolate platform-specific adapters, configure assets and permissions deliberately, and verify behavior on supported targets.

#### 1. Shared core, narrow adapters

Keep domain models, validation, application services, and most UI state in shared modules. Place filesystem paths, notifications, secure storage, window behavior, and permission prompts behind platform interfaces. Do not spread platform checks across business logic.

#### 2. Build configurations

Define development, test, and release profiles with explicit identifiers, endpoints, feature flags, logging levels, and signing settings. Configuration should be supplied through approved build inputs and secret stores, not embedded in .lumex source files.

#### 3. Assets and metadata

Provide required icons, names, versions, package identifiers, orientation rules, and accessibility metadata. Verify case-sensitive asset paths and licensing. A successful compiler run does not prove that packaging metadata is complete.

#### 4. Permissions

Request only permissions used by a visible feature, at the time the feature needs them. Document the reason, denial behavior, and recovery path. The app must remain stable when a user denies a nonessential permission.

#### 5. Two-platform exercise

- Create development builds for two supported Lumex targets.

- Record the toolchain and SDK versions.

- List shared modules and target-specific adapters.

- Configure unique development identifiers so test builds cannot overwrite production data.

- Run install, start, navigation, storage, network-failure, and accessibility smoke tests.

- Document differences in permissions, file locations, lifecycle, keyboard behavior, and packaging.

#### 6. Release readiness

Use a clean checkout and locked dependencies. Build in release mode, run tests before packaging, verify signing identity and certificate validity, inspect the produced artifact, and record a checksum. Never distribute a package signed with an unapproved development key.

#### Definition of done

Both targets build from documented commands, platform differences are confined to adapters, permission denial is handled, artifacts are signed as intended, and smoke-test evidence is retained.

**Practice:** Produce development builds for two platforms and document platform-specific differences.

#### Lesson 76 Quiz and Answers

- **Q:** What stays shared?  
  **A:** Domain, services, and most UI state.

- **Q:** What belongs in adapters?  
  **A:** Platform-specific behavior.

- **Q:** Where are secrets stored?  
  **A:** Approved protected configuration.

- **Q:** Should denied permission crash the app?  
  **A:** No.

- **Q:** Build two targets.  
  **A:** Record commands, versions, signing, and smoke-test evidence.

### Module 11 Widget Library: Complete Flutter 3.47 Widget Coverage in Lumex

**Purpose.** Module 11 is designed so that every UI widget in the Flutter 3.47 widget reference has a documented Lumex counterpart. The catalog below (Parts A to M) lists each Flutter widget with its Lumex widget name, required properties, optional properties, and events. It covers the 3.47 additions, the style-neutral core widgets (layout, text and effects, scrolling and slivers, gestures and focus, async/state/navigation/accessibility, animations), Material 3, and Cupertino. Lessons 71-77 introduce these families progressively; Lesson 77 uses them in the project.

**Naming and property rules.** Lumex widget names are lowercase snake_case and follow the existing UI keywords (col, row, grid, stack_z, scroll_view, list, text, btn, input, checkbox, switch_toggle, slider, dropdown, image, icon, badge, card, divider, spacer, modal, drawer, bottom_sheet, tabs, app_bar, bottom_nav, spinner, progress_bar, toast_show). Properties are snake_case (main_axis_alignment, on_pressed). Events are on_* handlers or builder closures. A null required handler such as on_pressed or on_changed renders the widget disabled. Flutter-specific object types (for example Matrix4, ImageProvider, SliverGridDelegate) are replaced by Lumex Edition 2.0 types. Per the compatibility rule, this widget catalog is non-core until separately standardized; all examples must still use Edition 2.0 syntax.

**Platform adaptation.** Material 3 and Cupertino widgets are not separate languages. Following Section 3.2 (Theme and Rendering Decoupling), one Lumex widget declaration is rendered by the active platform adapter and theme profile (Material on Android, Cupertino on iOS and macOS, Fluent on Windows). Where Cupertino has no Material equivalent (pickers, action sheet, context menu, sliding segmented control), a dedicated Lumex widget is provided.

#### Lesson-to-catalog map

| Lesson | Catalog parts taught |
| --- | --- |
| Lesson 71: Widget Fundamentals | Part B (layout basics), Part C (text, image, icon), Part I (btn and selection controls), Part J (input) |
| Lesson 72: State and Events | Part E (gestures, focus, drag and drop), Part F (builders for futures, streams, and listenable values) |
| Lesson 73: Layout and Responsive Design | Part B (complete), Part C (visual effects), Part D (scrolling, lists, grids, slivers), Part G (animations), Part H (adaptive navigation) |
| Lesson 74: Navigation and Forms | Part F (navigator, pop scope, overlay), Part H (app structure and navigation), Part J (forms and inputs), Part K (lists, chips, data display) |
| Lesson 75: Backend Services | Part F (async builders), Part L (progress, refresh, dialogs, snackbars) |
| Lesson 76: Platform Builds | Part A (3.47 additions), Part M (Cupertino), Part F (accessibility and semantics) |
| Lesson 77: Module 11 Project | All parts A to M; the project must use at least one widget from every part and pass the coverage checklist at the end of this catalog |

#### Illustrative widget composition

```
// Illustrative Lumex Edition 2.0 sketch
fn product_card(title: String, price: Float, on_buy: fn() -> Void) -> Widget
    return card(elevation: 1)
        list_tile(title: text(title), subtitle: text(str(price)), on_tap: on_buy)
```

#### Part A: New and Notable in Flutter 3.47

| Flutter widget | Lumex widget | Required properties | Optional properties | Events |
| --- | --- | --- | --- | --- |
| @Preview | preview | None | name, size, text_scale_factor, theme, wrapper, brightness | None |
| MaterialUiCompatibilityBridge | material_compat_bridge | child | None | None |
| FlViewRenderer | linux_view_renderer | view_id | None | None |
| SelectableRegion | selectable_region | focus_node, selection_controls, child | context_menu_builder, magnifier_configuration | Optional: on_selection_changed |

#### Part B: Layout, Sizing and Positioning

| Flutter widget | Lumex widget | Required properties | Optional properties | Events |
| --- | --- | --- | --- | --- |
| Container | box | None | child, width, height, padding, margin, color, decoration, foreground_decoration, alignment, constraints, transform, transform_alignment, clip_behavior | None |
| Row | row | None | children, main_axis_alignment, cross_axis_alignment, main_axis_size, text_direction, vertical_direction, text_baseline, spacing | None |
| Column | col | None | children, main_axis_alignment, cross_axis_alignment, main_axis_size, text_direction, vertical_direction, text_baseline, spacing | None |
| Flex | flex | direction | children, main_axis_alignment, cross_axis_alignment, main_axis_size, text_direction, vertical_direction, text_baseline, clip_behavior, spacing | None |
| Stack | stack_z | None | children, alignment, text_direction, fit, clip_behavior | None |
| IndexedStack | indexed_stack | None | children, alignment, text_direction, sizing, index | None |
| Positioned | positioned | child | left, top, right, bottom, width, height | None |
| PositionedDirectional | positioned_directional | child | start, end, top, bottom, width, height | None |
| Expanded | expanded | child | flex | None |
| Flexible | flexible | child | flex, fit | None |
| Padding | padding | padding | child | None |
| Align | align | None | child, alignment, width_factor, height_factor | None |
| Center | center | None | child, width_factor, height_factor | None |
| SizedBox | sized_box | None | child, width, height | None |
| ConstrainedBox | constrained_box | constraints | child | None |
| UnconstrainedBox | unconstrained_box | None | child, alignment, constrained_axis | None |
| OverflowBox | overflow_box | None | child, alignment, min_width, max_width, min_height, max_height | None |
| SizedOverflowBox | sized_overflow_box | size | child, alignment | None |
| AspectRatio | aspect_ratio | aspect_ratio | child | None |
| FractionallySizedBox | fractional_box | None | child, alignment, width_factor, height_factor | None |
| FittedBox | fitted_box | None | child, fit, alignment, clip_behavior | None |
| LimitedBox | limited_box | None | child, max_width, max_height | None |
| IntrinsicWidth | intrinsic_width | None | child, step_width, step_height | None |
| IntrinsicHeight | intrinsic_height | None | child | None |
| Baseline | baseline | baseline, baseline_type | child | None |
| Wrap | wrap | None | children, direction, alignment, spacing, run_alignment, run_spacing, cross_axis_alignment, text_direction, vertical_direction, clip_behavior | None |
| Flow | flow | delegate | children, clip_behavior | None |
| Table | table_layout | None | children, column_widths, default_column_width, text_direction, border, default_vertical_alignment, text_baseline | None |
| CustomSingleChildLayout | custom_single_layout | delegate | child | None |
| CustomMultiChildLayout | custom_multi_layout | delegate | children | None |
| LayoutBuilder | layout_builder | None | None | Required: builder |
| OrientationBuilder | orientation_builder | None | None | Required: builder |
| SafeArea | safe_area | child | left, top, right, bottom, minimum, maintain_bottom_view_padding | None |
| SliverSafeArea | sliver_safe_area | sliver | left, top, right, bottom, minimum, maintain_bottom_view_padding | None |
| MediaQuery | media_query | data, child | None | None |
| Spacer | spacer | None | flex | None |

#### Part C: Text, Typography, Images and Visual Effects

| Flutter widget | Lumex widget | Required properties | Optional properties | Events |
| --- | --- | --- | --- | --- |
| Text | text | data | style, strut_style, text_align, text_direction, locale, soft_wrap, overflow, text_scaler, max_lines, semantics_label, text_width_basis, text_height_behavior, selection_color | None |
| RichText | rich_text | text | text_align, text_direction, soft_wrap, overflow, text_scaler, max_lines, locale, strut_style, text_width_basis, text_height_behavior, selection_registrar, selection_color | Optional: span tap recognizer |
| DefaultTextStyle | default_text_style | style, child | text_align, soft_wrap, overflow, max_lines, text_width_basis, text_height_behavior | None |
| EditableText | editable_text | controller, focus_node, style, cursor_color, background_cursor_color | obscure_text, keyboard_type, max_lines, min_lines, read_only, autofocus, text_align, text_direction, autocorrect, enable_suggestions | Optional: on_changed, on_submitted, on_editing_complete, on_selection_changed, on_selection_handle_tapped, on_app_private_command |
| Image | image | image | width, height, color, opacity, color_blend_mode, fit, alignment, repeat, center_slice, match_text_direction, gapless_playback, is_anti_alias, filter_quality, semantic_label, exclude_from_semantics | Optional: frame_builder, loading_builder, error_builder |
| Icon | icon | icon | size, fill, weight, grade, optical_size, color, shadows, semantic_label, text_direction, apply_text_scaling | None |
| Opacity | opacity_box | opacity | child, always_include_semantics | None |
| DecoratedBox | decorated_box | decoration | child, position | None |
| Transform | transform | transform | child, origin, alignment, transform_hit_tests, filter_quality | None |
| RotatedBox | rotated_box | quarter_turns | child | None |
| ClipRect | clip_rect | None | child, clipper, clip_behavior | None |
| ClipRRect | clip_rounded | None | child, border_radius, clipper, clip_behavior | None |
| ClipOval | clip_oval | None | child, clipper, clip_behavior | None |
| ClipPath | clip_path | None | child, clipper, clip_behavior | None |
| BackdropFilter | backdrop_filter | filter | child, blend_mode | None |
| ImageFilter | image_filter | filter | child, blend_mode | None |
| CustomPaint | canvas_2d | None | painter, foreground_painter, size, is_complex, will_change, child | None |
| ShaderMask | shader_mask | None | child, blend_mode | Required: shader_callback |
| ColorFiltered | color_filtered | color_filter | child | None |
| Visibility | visibility | child | visible, replacement, maintain_state, maintain_animation, maintain_size, maintain_semantics, maintain_interactivity | None |
| Offstage | offstage | child | offstage | None |

#### Part D: Scrolling, Lists, Grids and Slivers

| Flutter widget | Lumex widget | Required properties | Optional properties | Events |
| --- | --- | --- | --- | --- |
| ListView | list | None | children, item_count, scroll_direction, reverse, controller, primary, physics, shrink_wrap, padding, item_extent, prototype_item, cache_extent, semantic_child_count, keyboard_dismiss_behavior | Required: item_builder for the builder form. Optional: find_child_index_callback |
| GridView | grid | grid_delegate | children, item_count, scroll_direction, reverse, controller, primary, physics, shrink_wrap, padding, cache_extent | Required: item_builder for the builder form. Optional: find_child_index_callback |
| SingleChildScrollView | scroll_view | None | child, scroll_direction, reverse, padding, primary, physics, controller, drag_start_behavior, clip_behavior, keyboard_dismiss_behavior | None |
| PageView | page_view | None | children, item_count, scroll_direction, reverse, controller, physics, page_snapping, allow_implicit_scrolling, pad_ends | Required: item_builder for the builder form. Optional: on_page_changed |
| ListWheelScrollView | wheel_list | item_extent, children | controller, physics, diameter_ratio, perspective, off_axis_fraction, use_magnifier, magnification, over_and_under_center_opacity, squeeze | Optional: on_selected_item_changed |
| CustomScrollView | sliver_scroll_view | None | slivers, scroll_direction, reverse, controller, primary, physics, shrink_wrap, center, anchor, cache_extent | None |
| NestedScrollView | nested_scroll_view | body | controller, scroll_direction, reverse, physics, float_header_slivers | Required: header_sliver_builder |
| SliverList | sliver_list | delegate | None | None |
| SliverFixedExtentList | sliver_fixed_list | delegate, item_extent | None | None |
| SliverPrototypeExtentList | sliver_prototype_list | delegate, prototype_item | None | None |
| SliverGrid | sliver_grid | delegate, grid_delegate | None | None |
| SliverToBoxAdapter | sliver_box | None | child | None |
| SliverPadding | sliver_padding | padding | sliver | None |
| SliverPersistentHeader | sliver_header | delegate | pinned, floating | None |
| SliverFillRemaining | sliver_fill_remaining | None | child, has_scroll_body, fill_overscroll | None |
| SliverFillViewport | sliver_fill_viewport | delegate | viewport_fraction | None |
| Scrollbar | scrollbar | child | controller, thumb_visibility, track_visibility, thickness, radius, interactive, scrollbar_orientation | Optional: notification_predicate |
| RawScrollbar | raw_scrollbar | child | controller, thumb_visibility, track_visibility, thickness, radius, interactive, scrollbar_orientation | Optional: notification_predicate |
| NotificationListener | notification_listener | child | None | Optional: on_notification |
| InteractiveViewer | interactive_viewer | child | clip_behavior, pan_axis, boundary_margin, constrained, max_scale, min_scale, pan_enabled, scale_enabled, transformation_controller | Optional: on_interaction_start, on_interaction_update, on_interaction_end |

#### Part E: Gestures, Focus, Drag and Drop

| Flutter widget | Lumex widget | Required properties | Optional properties | Events |
| --- | --- | --- | --- | --- |
| GestureDetector | gesture | None | child, behavior, exclude_from_semantics, drag_start_behavior, trackpad_scroll_causes_scale | Optional: on_tap, on_tap_down, on_tap_up, on_tap_cancel, on_secondary_tap, on_double_tap, on_long_press, on_long_press_start, on_long_press_move_update, on_long_press_end, on_vertical_drag_start, on_vertical_drag_update, on_vertical_drag_end, on_horizontal_drag_start, on_horizontal_drag_update, on_horizontal_drag_end, on_pan_start, on_pan_update, on_pan_end, on_scale_start, on_scale_update, on_scale_end, on_force_press_start |
| Listener | pointer_listener | None | child, behavior | Optional: on_pointer_down, on_pointer_move, on_pointer_up, on_pointer_hover, on_pointer_cancel, on_pointer_pan_zoom_start, on_pointer_pan_zoom_update, on_pointer_pan_zoom_end, on_pointer_signal |
| MouseRegion | mouse_region | None | child, cursor, opaque, hit_test_behavior | Optional: on_enter, on_exit, on_hover |
| IgnorePointer | ignore_pointer | None | child, ignoring | None |
| AbsorbPointer | absorb_pointer | None | child, absorbing | None |
| Draggable | draggable | child, feedback | data, axis, child_when_dragging, feedback_offset, drag_anchor_strategy, max_simultaneous_drags, hit_test_behavior | Optional: on_drag_started, on_drag_update, on_draggable_canceled, on_drag_end, on_drag_completed |
| LongPressDraggable | long_press_draggable | child, feedback | data, axis, child_when_dragging, feedback_offset, drag_anchor_strategy, max_simultaneous_drags, hit_test_behavior | Optional: on_drag_started, on_drag_update, on_draggable_canceled, on_drag_end, on_drag_completed |
| DragTarget | drag_target | None | hit_test_behavior | Required: builder. Optional: on_will_accept_with_details, on_accept_with_details, on_leave, on_move |
| Dismissible | dismissible | key, child | background, secondary_background, direction, resize_duration, dismiss_thresholds, movement_duration, cross_axis_end_offset, behavior | Optional: on_dismissed, confirm_dismiss, on_resize, on_update |
| Focus | focus | None | child, focus_node, parent_node, autofocus, can_request_focus, skip_traversal, descendants_are_focusable, descendants_are_traversable, include_semantics, debug_label | Optional: on_focus_change, on_key_event |
| FocusScope | focus_scope | None | child, focus_node, parent_node, autofocus, can_request_focus, skip_traversal, descendants_are_focusable, descendants_are_traversable, include_semantics, debug_label | Optional: on_focus_change, on_key_event |
| FocusTraversalGroup | focus_group | child | policy, descendants_are_focusable, descendants_are_traversable | None |
| FocusTraversalOrder | focus_order | order, child | None | None |
| Shortcuts | shortcuts | shortcuts, child | debug_label | None |
| Actions | actions | actions, child | dispatcher | None |
| CallbackShortcuts | callback_shortcuts | bindings, child | None | None |

#### Part F: Async, State, Navigation and Accessibility

| Flutter widget | Lumex widget | Required properties | Optional properties | Events |
| --- | --- | --- | --- | --- |
| FutureBuilder | future_builder | None | future, initial_data | Required: builder |
| StreamBuilder | stream_builder | None | stream, initial_data | Required: builder |
| ValueListenableBuilder | value_builder | value_listenable | child | Required: builder |
| ListenableBuilder | listenable_builder | listenable | child | Required: builder |
| AnimatedBuilder | animated_builder | animation | child | Required: builder |
| Navigator | navigator | None | pages, initial_route, observers, request_focus, restoration_scope_id, route_directional | Optional: on_generate_route, on_generate_initial_routes, on_unknown_route, on_did_remove_page |
| PopScope | pop_scope | child | can_pop | Optional: on_pop_invoked_with_result |
| Overlay | overlay | None | initial_entries, clip_behavior | None |
| OverlayPortal | overlay_portal | controller | child, clip_behavior | Required: overlay_child_builder |
| Semantics | semantics | None | child, label, hint, value, button, header, enabled, checked, selected, toggled, obscured, read_only, focusable, focused | Optional: on_tap, on_long_press, on_scroll_left, on_scroll_right, on_scroll_up, on_scroll_down, on_increase, on_decrease |
| MergeSemantics | merge_semantics | None | child | None |
| ExcludeSemantics | exclude_semantics | None | child, excluding | None |
| RepaintBoundary | repaint_boundary | None | child | None |

#### Part G: Implicit and Explicit Animations

| Flutter widget | Lumex widget | Required properties | Optional properties | Events |
| --- | --- | --- | --- | --- |
| AnimatedContainer | animated_box | duration | curve, child, alignment, padding, color, decoration, foreground_decoration, width, height, constraints, margin, transform | Optional: on_end |
| AnimatedOpacity | animated_opacity | opacity, duration | curve, child, always_include_semantics | Optional: on_end |
| AnimatedPadding | animated_padding | padding, duration | curve, child | Optional: on_end |
| AnimatedAlign | animated_align | alignment, duration | curve, child, width_factor, height_factor | Optional: on_end |
| AnimatedPositioned | animated_positioned | child, duration | curve, left, top, right, bottom, width, height | Optional: on_end |
| AnimatedSize | animated_size | duration | child, alignment, curve, reverse_duration, clip_behavior | Optional: on_end |
| AnimatedCrossFade | animated_cross_fade | first_child, second_child, cross_fade_state, duration | first_curve, second_curve, size_curve, alignment, reverse_duration, layout_builder, exclude_bottom_focus | None |
| AnimatedSwitcher | animated_switcher | duration | child, reverse_duration, switch_in_curve, switch_out_curve | Optional: transition_builder, layout_builder |
| AnimatedDefaultTextStyle | animated_text_style | child, style, duration | text_align, soft_wrap, overflow, max_lines, text_width_basis, curve | Optional: on_end |
| TweenAnimationBuilder | tween_builder | tween, duration | curve, child | Required: builder. Optional: on_end |
| FadeTransition | fade_transition | opacity | child | None |
| ScaleTransition | scale_transition | scale | child, alignment, filter_quality | None |
| RotationTransition | rotation_transition | turns | child, alignment, filter_quality | None |
| SlideTransition | slide_transition | position | child, text_direction, filter_quality | None |
| SizeTransition | size_transition | size_factor | child, axis, axis_alignment | None |
| Hero | hero | tag, child | create_rect_tween, flight_shuttle_builder, placeholder_builder, transition_on_user_gestures | None |

#### Part H: App Structure and Navigation (Material 3)

| Flutter widget | Lumex widget | Required properties | Optional properties | Events |
| --- | --- | --- | --- | --- |
| MaterialApp | app | None | navigator_key, home, routes, initial_route, observers, title, color, theme, dark_theme, high_contrast_theme, theme_mode, locale, localizations_delegates, supported_locales, router_config, debug_show_checked_mode_banner, scaffold_messenger_key | Optional: on_generate_route, on_generate_initial_routes, on_unknown_route, on_navigation_notification, builder, on_generate_title |
| Scaffold | scaffold | None | app_bar, body, floating_action_button, floating_action_button_location, floating_action_button_animator, persistent_footer_buttons, drawer, end_drawer, bottom_navigation_bar, bottom_sheet, background_color, resize_to_avoid_bottom_inset, primary, extend_body, extend_body_behind_app_bar | Optional: on_drawer_changed, on_end_drawer_changed |
| AppBar | app_bar | None | leading, automatically_imply_leading, title, actions, flexible_space, bottom, elevation, scrolled_under_elevation, shadow_color, surface_tint_color, shape, background_color, foreground_color, icon_theme, center_title, title_spacing, toolbar_height | Optional: notification_predicate |
| SliverAppBar | sliver_app_bar | None | leading, title, actions, flexible_space, bottom, elevation, expanded_height, floating, pinned, snap, stretch, background_color | Optional: on_stretch_trigger |
| BottomNavigationBar | bottom_nav | items | current_index, elevation, type, fixed_color, background_color, icon_size, selected_item_color, unselected_item_color, selected_font_size, unselected_font_size, show_selected_labels, show_unselected_labels | Optional: on_tap |
| NavigationBar | nav_bar | destinations | selected_index, background_color, elevation, shadow_color, surface_tint_color, indicator_color, indicator_shape, label_behavior, height, animation_duration | Optional: on_destination_selected |
| NavigationRail | nav_rail | destinations, selected_index | background_color, extended, leading, trailing, elevation, group_alignment, label_type, indicator_color, indicator_shape, min_width, min_extended_width, use_indicator | Optional: on_destination_selected |
| NavigationDrawer | nav_drawer | children | selected_index, background_color, shadow_color, surface_tint_color, elevation, indicator_color, indicator_shape, tile_padding | Optional: on_destination_selected |
| Drawer | drawer | None | background_color, elevation, shadow_color, surface_tint_color, shape, width, child, semantic_label, clip_behavior | None |
| TabBar | tabs | tabs | controller, is_scrollable, padding, indicator_color, indicator_weight, indicator_padding, indicator, indicator_size, divider_color, divider_height, label_color, label_style, unselected_label_color, unselected_label_style, tab_alignment | Optional: on_tap |
| TabBarView | tab_view | children | controller, physics, drag_start_behavior, viewport_fraction, clip_behavior | None |
| BottomAppBar | bottom_app_bar | None | color, elevation, shape, clip_behavior, notch_margin, child, padding, surface_tint_color, shadow_color, height | None |

#### Part I: Buttons and Selection Controls

| Flutter widget | Lumex widget | Required properties | Optional properties | Events |
| --- | --- | --- | --- | --- |
| ElevatedButton | btn | child | style, focus_node, autofocus, clip_behavior, states_controller | Required: on_pressed. Optional: on_long_press, on_hover, on_focus_change |
| FilledButton | btn_filled | child | style, focus_node, autofocus, clip_behavior, states_controller | Required: on_pressed. Optional: on_long_press, on_hover, on_focus_change |
| FilledButton.tonal | btn_tonal | child | style, focus_node, autofocus, clip_behavior, states_controller | Required: on_pressed. Optional: on_long_press, on_hover, on_focus_change |
| OutlinedButton | btn_outline | child | style, focus_node, autofocus, clip_behavior, states_controller | Required: on_pressed. Optional: on_long_press, on_hover, on_focus_change |
| TextButton | btn_text | child | style, focus_node, autofocus, clip_behavior, states_controller | Required: on_pressed. Optional: on_long_press, on_hover, on_focus_change |
| IconButton | icon_btn | icon | icon_size, visual_density, padding, alignment, splash_radius, color, focus_color, hover_color, highlight_color, splash_color, disabled_color, focus_node, autofocus, tooltip, enable_feedback, constraints, style, is_selected, selected_icon | Required: on_pressed. Optional: on_long_press, on_hover, on_focus_change |
| IconButton.filled / filledTonal / outlined | icon_btn_filled, icon_btn_tonal, icon_btn_outline | icon | same optional properties as icon_button | Required: on_pressed. Optional: on_long_press, on_hover, on_focus_change |
| FloatingActionButton | fab | None | child, tooltip, foreground_color, background_color, focus_color, hover_color, splash_color, hero_tag, elevation, focus_elevation, hover_elevation, highlight_elevation, disabled_elevation, mini, shape, clip_behavior, autofocus, is_extended | Required: on_pressed |
| FloatingActionButton.small / .large | fab_small, fab_large | None | same optional properties as floating_action_button | Required: on_pressed |
| FloatingActionButton.extended | fab_extended | label | icon, tooltip, foreground_color, background_color, elevation, shape, clip_behavior, autofocus | Required: on_pressed |
| SegmentedButton | segmented_btn | segments, selected | multi_selection_enabled, empty_selection_allowed, style, show_selected_icon, selected_icon | Optional: on_selection_changed |
| PopupMenuButton | popup_menu | None | initial_value, tooltip, elevation, shadow_color, surface_tint_color, padding, child, splash_radius, icon, icon_size, offset, enabled, shape, color, position, clip_behavior, use_root_navigator | Required: item_builder. Optional: on_opened, on_selected, on_canceled |
| DropdownButton | dropdown | items | selected_item_builder, value, hint, disabled_hint, elevation, style, underline, icon, icon_disabled_color, icon_enabled_color, icon_size, is_dense, is_expanded, item_height, focus_color, focus_node, autofocus, dropdown_color, menu_max_height, enable_feedback, alignment, border_radius | Required: on_changed. Optional: on_tap |
| DropdownMenu | dropdown_menu | dropdown_menu_entries | enabled, width, menu_height, leading_icon, trailing_icon, label, hint_text, helper_text, error_text, selected_trailing_icon, enable_filter, enable_search, keyboard_type, text_style, input_decoration_theme, menu_style, controller, initial_selection, request_focus_on_tap, expanded_insets, filter_callback, search_callback | Optional: on_selected |
| Checkbox | checkbox | value | tristate, active_color, fill_color, check_color, focus_color, hover_color, overlay_color, splash_radius, material_tap_target_size, visual_density, focus_node, autofocus, shape, side, is_error | Required: on_changed. Optional: on_focus_change |
| CheckboxListTile | checkbox_tile | value | title, subtitle, secondary, control_affinity, plus checkbox optional properties | Required: on_changed. Optional: on_focus_change |
| Switch | switch_toggle | value | active_color, active_track_color, inactive_thumb_color, inactive_track_color, active_thumb_image, inactive_thumb_image, thumb_color, track_color, track_outline_color, thumb_icon, material_tap_target_size, drag_start_behavior, focus_node, autofocus | Required: on_changed. Optional: on_active_thumb_image_error, on_inactive_thumb_image_error, on_focus_change |
| SwitchListTile | switch_tile | value | title, subtitle, secondary, control_affinity, plus switch optional properties | Required: on_changed. Optional: on_active_thumb_image_error, on_inactive_thumb_image_error, on_focus_change |
| Radio | radio | value, group_value | toggleable, active_color, fill_color, focus_color, hover_color, overlay_color, splash_radius, material_tap_target_size, visual_density, focus_node, autofocus | Required: on_changed. Optional: on_focus_change |
| RadioListTile | radio_tile | value, group_value | title, subtitle, secondary, plus radio optional properties | Required: on_changed. Optional: on_focus_change |
| Slider | slider | value | secondary_track_value, min, max, divisions, label, active_color, inactive_color, secondary_active_color, thumb_color, overlay_color, focus_node, autofocus, allowed_interaction | Required: on_changed. Optional: on_change_start, on_change_end |
| RangeSlider | range_slider | values | min, max, divisions, labels, active_color, inactive_color, overlay_color | Required: on_changed. Optional: on_change_start, on_change_end |

### Lesson 77: Module 11 Project

**Project objective.** Build a responsive Lumex client connected to the Lesson 75 service, with clear loading, empty, validation, conflict, offline, timeout, and unexpected-error states.

#### Required architecture

Use separate modules for UI widgets, screen state and events, application services, transport, models, validation, and platform adapters. The UI must depend on interfaces rather than a concrete network client.

#### Implementation sequence

- Write the list, create, and detail user stories and acceptance criteria.

- Define request, response, and screen-state models.

- Implement a fake service and complete the UI flow before connecting the real service.

- Add create and read operations with cancellation and timeout behavior.

- Implement responsive one-column and two-column layouts.

- Add loading, empty, offline, retry, conflict, not-found, unauthorized, and generic failure presentations.

- Build for two targets using the Lesson 76 configuration approach.

#### Offline and retry policy

Show whether displayed data is fresh, cached, or unavailable. Retry only operations documented as safe. Do not automatically replay a create request unless the service supports idempotency. Preserve an unsent draft and let the user retry deliberately.

#### Required tests

- Widget tests for list, create, detail, loading, empty, and each error state.

- Integration tests against a controlled service instance.

- Duplicate-submit and stale-response tests.

- Responsive tests below and above the chosen breakpoint.

- Keyboard, screen-reader label, focus-order, and enlarged-text checks.

- Smoke tests on two packaged targets.

#### Project evidence

Submit .lumex source files, service contract, architecture diagram, test report, screenshots for major states, multi-platform build instructions, known limitations, and a short demonstration script.

#### Definition of done

The client completes list, create, and detail workflows; handles invalid and unreliable conditions safely; contains no embedded secret; passes automated tests; and can be rebuilt on two documented targets.

**Deliverable:** Working list, create, detail, offline/error feedback, and multi-platform build instructions.

#### Lesson 77 Quiz and Answers

- **Q:** What does the project connect?  
  **A:** A responsive client and Lumex service.

- **Q:** Why start with a fake service?  
  **A:** To complete and test UI flow independently.

- **Q:** What offline data state must be shown?  
  **A:** Fresh, cached, or unavailable.

- **Q:** When is automatic create retry safe?  
  **A:** Only with an idempotency design.

- **Q:** Prove completion.  
  **A:** Pass UI, integration, responsive, accessibility, and two-target smoke tests.

## Module 12: Architecture, Security, Delivery, and Capstone (Lessons 78-84)

### Lesson 78: Package and Dependency Management

**Learning objectives.** Select dependencies deliberately, constrain compatible versions, preserve reproducible resolution data, evaluate supply-chain risk, and update or roll back safely.

#### 1. Every dependency has a cost

Before adding a package, document the capability it provides, why the standard library or a small local module is insufficient, maintainer and release health, license, supported Lumex/runtime versions, transitive dependency count, and security history.

#### 2. Manifest and lock data

The manifest expresses allowed version ranges; the lock data records the exact resolved graph. Commit both when the Lumex package manager supports lock files. CI and release builds must use frozen or locked resolution and fail when resolution would modify the lock data.

#### 3. Safe addition workflow

- Create a clean branch.

- Add one direct dependency with the narrowest compatible constraint.

- Resolve and inspect direct and transitive packages.

- Run license and vulnerability checks.

- Build and run the complete test suite.

- Record why the dependency is needed and what code owns it.

- Commit manifest and lock changes together.

#### 4. Updating

Read the changelog and migration notes, update one risk group at a time, regenerate lock data, review graph changes, and run tests plus a representative performance check. Major-version updates require explicit compatibility review; security updates may be urgent but still require controlled verification.

#### 5. Rollback

Retain the previous manifest and lock data. If an update fails, restore both files, clear only the documented package cache when necessary, rebuild from a clean workspace, and confirm the artifact checksum or dependency report matches the previous known-good state.

#### Practice

Create lesson78_dependencies with one justified package. Produce before-and-after dependency trees, record the exact resolved versions, perform a controlled update, then restore the previous lock state and prove the build is reproducible.

#### Definition of done

No unreviewed package is present, versions are reproducible, licenses and vulnerabilities are assessed, and update and rollback evidence is recorded.

**Practice:** Add one dependency, inspect its transitive dependencies, update safely, and roll back.

#### Lesson 78 Quiz and Answers

- **Q:** What does a manifest declare?  
  **A:** Allowed dependencies and versions.

- **Q:** What does lock data record?  
  **A:** Exact resolved versions.

- **Q:** Why inspect transitive packages?  
  **A:** They add risk, licenses, and vulnerabilities.

- **Q:** What must rollback restore?  
  **A:** Manifest and lock state.

- **Q:** Prove reproducibility.  
  **A:** Rebuild from clean locked inputs and compare evidence.

### Lesson 79: Application Architecture

**Learning objectives.** Separate domain, application, interface, and infrastructure concerns; express dependency direction clearly; and avoid abstractions that add indirection without protecting a real boundary.

#### 1. Four practical layers

- **Domain:** entities, value rules, and business decisions.

- **Application:** use cases, commands, queries, and transaction coordination.

- **Interface:** UI screens, API routes, and serialization.

- **Infrastructure:** database, network, filesystem, logging adapters, and platform services.

Dependencies should point inward. Domain code must not import UI, database, or transport modules.

#### 2. Inventory example

Use Product and StockMovement as domain concepts; ReceiveStock and IssueStock as application use cases; list/detail forms and HTTP routes as interfaces; and SQL or file repositories as infrastructure. An application service depends on a repository contract, while the concrete repository implements that contract.

**Illustrative domain rule:** public fn can_issue(available: number, requested: number) : bool { return requested > 0 and requested <= available }

#### 3. Boundary rules

Pass domain-oriented values across boundaries. Convert external strings, timestamps, and database nulls at the edge. Do not let persistence records become public API models. Keep transaction ownership in the application or infrastructure boundary, not in widgets.

#### 4. Avoid overengineering

Create an interface when multiple implementations, isolation in tests, or protection from a volatile dependency justifies it. Do not create one interface and factory for every small function. Prefer simple modules until a boundary has measurable value.

#### Practice

- Draw the module diagram for a small inventory application.

- Place each model, use case, screen, route, repository, and adapter.

- Mark allowed dependency direction.

- Implement ReceiveStock with an in-memory repository test double.

- Add a concrete persistence adapter without changing domain tests.

#### Architecture tests

Verify domain modules do not import interface or infrastructure modules, use cases can run with fake repositories, and serialization changes do not alter domain logic.

#### Definition of done

Responsibilities and dependency direction are explicit, business rules run without external systems, and each abstraction protects a genuine boundary.

**Practice:** Draw boundaries for a small inventory application and place each module correctly.

#### Lesson 79 Quiz and Answers

- **Q:** Name four layers.  
  **A:** Domain, application, interface, infrastructure.

- **Q:** Which way should dependencies point?  
  **A:** Inward.

- **Q:** Should domain import database code?  
  **A:** No.

- **Q:** When is an interface justified?  
  **A:** When it protects a real variable boundary or supports testing.

- **Q:** Swap repositories.  
  **A:** Domain/use-case tests remain unchanged.

### Lesson 80: Security Fundamentals

**Learning objectives.** Treat all external data as untrusted, protect secrets, parameterize persistence, enforce least privilege, design secure defaults, and verify controls with negative tests.

#### 1. Threat-oriented design

Identify assets, trust boundaries, entry points, privileged operations, likely abuse cases, and required evidence before implementation. Security is a system property; client-side checks alone do not protect a backend resource.

#### 2. Validate input and encode output

Validate type, length, range, format, allowed values, and cross-field rules at the receiving boundary. Normalize only when the rule is explicit. Encode output for its destination context. Do not build SQL, shell commands, paths, or markup by concatenating untrusted values.

#### 3. Authentication and authorization

Authentication establishes identity; authorization decides whether that identity can perform an action on a resource. Enforce authorization on every protected server operation. Default to deny, minimize roles and scopes, and test horizontal and vertical privilege escalation.

#### 4. Secrets and sensitive data

Load secrets from an approved secret store or protected environment at runtime. Never place passwords, tokens, private keys, or production endpoints in .lumex source, logs, screenshots, tests, or package metadata. Define rotation and revocation procedures.

#### 5. Unsafe-sample review

- Find query concatenation and replace it with parameter binding.

- Remove embedded credentials and rotate any exposed value.

- Add server-side ownership or role checks.

- Restrict file paths to an approved root and reject traversal.

- Apply size limits and rate limits at exposed boundaries.

- Replace detailed external errors with stable safe messages and correlation IDs.

#### Minimum security tests

- Injection strings are treated as data.

- Path traversal and oversized payloads are rejected.

- Expired, missing, and invalid credentials fail safely.

- A user cannot read or modify another user's resource without permission.

- Logs and error responses contain no secret or sensitive payload.

#### Definition of done

Known trust boundaries have controls, secrets are externalized, least privilege is applied, persistence is parameterized, and negative tests demonstrate enforcement.

**Practice:** Review an intentionally unsafe sample and correct injection, secret, and authorization risks.

#### Lesson 80 Quiz and Answers

- **Q:** What is least privilege?  
  **A:** Only the minimum required access.

- **Q:** Where should secrets be stored?  
  **A:** An approved secret store/protected environment.

- **Q:** Why parameterize queries?  
  **A:** To prevent injection.

- **Q:** Is client authorization enough?  
  **A:** No, enforce it server-side.

- **Q:** Run negative tests.  
  **A:** Verify injection, traversal, oversized data, invalid credentials, and privilege violations are blocked.

### Lesson 81: Logging, Monitoring, and Auditability

**Learning objectives.** Produce useful structured telemetry, follow one operation across components, define service indicators and alerts, retain audit evidence, and exclude secrets and unnecessary personal data.

#### 1. Logs, metrics, traces, and audit records

Logs describe discrete events, metrics summarize numeric behavior over time, traces connect work across components, and audit records provide controlled evidence of security- or business-significant actions. Do not treat one stream as a substitute for all others.

#### 2. Structured logging

Use stable fields such as timestamp, level, event name, service, environment, correlation_id, request_id, duration_ms, outcome, and safe resource identifiers. Avoid free-form concatenation when a structured field is available.

**Illustrative Lumex logging:** public fn log_completion(correlation_id: string, elapsed_ms: number) : void { log_info("event=request_completed correlation_id=" + correlation_id + " duration_ms=" + str(elapsed_ms)) }

#### 3. Correlation

Create or accept a correlation ID at the entry boundary, validate its format, and propagate it through UI request, service, repository, and outbound calls. Generate separate span or request IDs where needed. Correlation IDs aid investigation but are not authentication tokens.

#### 4. Privacy and security

Never log passwords, access tokens, private keys, session cookies, full payment data, or sensitive request bodies. Mask or omit personal data and define retention and access controls. Ensure debug logging cannot be enabled accidentally in production.

#### 5. Monitoring and alerting

Track request rate, error rate, latency percentiles, saturation, queue depth, dependency failures, and build version. Alerts should represent actionable user or service impact, include a runbook, and avoid thresholds that generate repeated noise.

#### 6. Trace exercise

- Submit one request from the client.

- Follow its correlation ID through service and repository events.

- Confirm success and failure paths emit a final outcome and duration.

- Trigger a controlled dependency failure.

- Verify the alert fires once, links to evidence, and clears after recovery.

#### Auditability

For a sensitive change, record actor, action, target, time, outcome, and approved context without storing secret values. Protect audit records from ordinary modification and synchronize clocks.

#### Definition of done

A request can be traced end to end, dashboards expose key indicators, an alert is proven, and review confirms that telemetry contains no prohibited data.

**Practice:** Trace one request from UI to service to database and test an alert condition.

#### Lesson 81 Quiz and Answers

- **Q:** What do logs describe?  
  **A:** Discrete events.

- **Q:** What do metrics summarize?  
  **A:** Numeric behavior over time.

- **Q:** What connects a request across systems?  
  **A:** Correlation/trace identifiers.

- **Q:** Should tokens be logged?  
  **A:** No.

- **Q:** Prove monitoring.  
  **A:** Trace a request, trigger one failure alert, and verify safe evidence.

### Lesson 82: Documentation and API Contracts

**Learning objectives.** Write documentation that lets another developer install, build, use, test, operate, and troubleshoot the software; and define API contracts that can evolve without surprising consumers.

#### 1. Documentation set

Maintain a README for entry-level use, module overviews for design intent, API references for public contracts, operational instructions for deployment and recovery, and decision records for important trade-offs. Keep documentation close to the version of code it describes.

#### 2. Public function documentation

For each public fn, document purpose, parameters, return value, errors, side effects, concurrency or ownership expectations, complexity when material, and one valid example. Document constraints rather than restating the function name.

#### 3. API contract

Show request and response examples, field types, required and optional status, validation limits, authentication, authorization, idempotency, pagination, error codes, compatibility policy, and deprecation schedule. Examples must match automated contract tests.

#### 4. README tutorial

- State the problem and supported Lumex/runtime versions.

- List prerequisites and exact setup steps.

- Show locked dependency installation, test, and build commands.

- Provide a minimal working example using .lumex source.

- Explain configuration and secret handling without printing secret values.

- Add architecture, troubleshooting, release, and support sections.

#### 5. Troubleshooting format

Organize each issue as symptom, likely causes, safe diagnostic steps, resolution, and escalation evidence. Include exact error codes and locations of safe logs. Do not advise disabling security controls as a routine fix.

#### 6. Documentation tests

Run commands from a clean environment, compile examples, validate links, compare API schemas with implementations, and fail CI when generated reference material is stale.

#### Definition of done

A new developer can reproduce the build and basic workflow from the documentation alone, public contracts are complete, examples are tested, and compatibility commitments are explicit.

**Practice:** Create a README, module overview, API examples, and troubleshooting section.

#### Lesson 82 Quiz and Answers

- **Q:** What should a README enable?  
  **A:** Setup, build, use, test, and troubleshooting.

- **Q:** What should public fn docs include?  
  **A:** Purpose, inputs, output, errors, side effects, and example.

- **Q:** What belongs in an API contract?  
  **A:** Fields, validation, security, outcomes, errors, and compatibility.

- **Q:** Should examples be tested?  
  **A:** Yes.

- **Q:** Validate documentation.  
  **A:** Follow it from a clean environment and compile every example.

### Lesson 83: Build, Test, and Release Automation

**Learning objectives.** Build a pipeline that provides fast feedback, enforces quality and security gates, creates reproducible artifacts, and promotes an immutable release through controlled environments.

#### 1. Pipeline stages

- Checkout the exact revision in a clean environment.

- Restore locked dependencies.

- Verify formatting and generated files.

- Run static analysis with warnings treated according to policy.

- Run unit, integration, contract, and required UI tests.

- Scan dependencies, secrets, and artifacts.

- Build and package once.

- Sign, checksum, publish, and retain provenance.

- Promote the same artifact after approval.

#### 2. Fast and deterministic feedback

Run cheap checks first and parallelize independent jobs. Pin toolchain and action versions. Freeze time, randomness, locale, and external services in tests where practical. A retry may diagnose a flaky test but must not silently convert instability into success.

#### 3. Quality gates

Fail the pipeline on formatting drift, compiler warnings prohibited by policy, failed tests, contract incompatibility, embedded secret findings, or vulnerabilities above the approved severity threshold. Define documented exception ownership and expiry rather than bypassing gates informally.

#### 4. Versioning and artifacts

Derive version information from the approved release process, include source revision and build metadata, and generate checksums and a dependency inventory. Build once; do not rebuild separately for each environment because the resulting artifact may differ.

#### 5. Deployment and rollback

Use environment-specific configuration injected at deployment. Run health and smoke checks, observe key indicators, and stop promotion on regression. Roll back to a known immutable artifact and treat data migration rollback as a separately designed operation.

#### Practice pipeline

Implement a pipeline for the Module 11 project that fails on a deliberately misformatted file, a warning, a failing test, an embedded test secret, and a vulnerable dependency fixture. Then correct each issue and produce a signed or checksummed release artifact from a clean run.

#### Definition of done

The pipeline is repeatable, protects required gates, publishes one traceable artifact, supports controlled promotion and rollback, and stores test and security evidence.

**Practice:** Define a pipeline that fails on formatting, warnings, test failures, or vulnerable dependencies.

#### Lesson 83 Quiz and Answers

- **Q:** What should run first in CI?  
  **A:** Fast checks such as formatting and static analysis.

- **Q:** Why pin tools?  
  **A:** Reproducibility.

- **Q:** Should a release be rebuilt per environment?  
  **A:** No; promote the same artifact.

- **Q:** What accompanies an artifact?  
  **A:** Version, checksum, revision, and dependency evidence.

- **Q:** Test pipeline gates.  
  **A:** Prove format, warning, test, secret, and vulnerability failures block release.

### Lesson 84: Final Capstone

**Capstone objective.** Integrate the full course into a production-style Lumex application using approved fn syntax and .lumex source files, with documented requirements, architecture, security, tests, operations, and reproducible delivery.

#### 1. Choose a bounded problem

Select a problem with at least three user workflows, persistent data, validation, authorization, a responsive interface or API consumer, and one recoverable external failure. Examples include inventory control, controlled-document requests, maintenance work orders, or laboratory sample tracking. Keep the scope small enough to finish and test thoroughly.

#### 2. Required planning

- Write functional and nonfunctional requirements.

- Define users, roles, data classification, and trust boundaries.

- Create acceptance criteria and an explicit out-of-scope list.

- Draw module, data, and deployment diagrams.

- Define API and persistence contracts before implementation.

- Create a risk register covering security, integrity, availability, privacy, and release risks.

#### 3. Required implementation

Use domain, application, interface, and infrastructure boundaries. Implement validation at client and authoritative server boundaries, parameterized persistence, structured errors, authentication and authorization, state and event handling, responsive layouts, safe configuration, structured logs with correlation IDs, and platform adapters where applicable.

#### 4. Quality strategy

Include unit tests for business rules, integration tests for persistence and service contracts, end-to-end tests for critical workflows, negative security tests, accessibility checks, performance measurements for one important operation, and failure-injection tests for timeout or dependency failure.

#### 5. Delivery automation

Pin the toolchain and dependencies, run formatting and static analysis, execute all tests, scan for secrets and vulnerable packages, create one release artifact, record its checksum and dependency inventory, and document deployment, health verification, backup, recovery, and rollback.

#### 6. Demonstration scenario

- Start from a clean environment.

- Build and launch using documented commands.

- Complete a normal workflow.

- Show invalid input and authorization rejection.

- Demonstrate a recoverable offline, timeout, or dependency failure.

- Trace the operation with a correlation ID.

- Run the automated pipeline and identify the produced artifact.

#### Submission package

- All earlier module projects retained in the repository.

- Capstone .lumex source, manifest, and lock data.

- Requirements, architecture, data model, API contract, and threat assessment.

- Automated tests and a summarized test report.

- Build and release pipeline definition.

- Operations, troubleshooting, backup, recovery, and rollback instructions.

- A five-to-ten-minute demonstration and lessons-learned report.

#### Evaluation rubric

Evaluate correctness and completeness (25 percent), architecture and maintainability (15 percent), tests and reliability (20 percent), security and privacy (15 percent), user experience and accessibility (10 percent), automation and reproducibility (10 percent), and documentation and demonstration (5 percent).

#### Definition of done

The project formats cleanly, compiles without warnings, passes unit and integration tests, handles invalid input and controlled failures, contains no embedded secret, enforces authorization, produces traceable logs and reproducible artifacts, and can be operated or reviewed by another developer from the supplied documentation.

**Required work:** Write requirements, design modules, model data, implement UI and service layers, validate and persist data, add structured errors, tests, security controls, logs, documentation, and an automated build.

**Acceptance criteria:** The project formats cleanly, compiles without warnings, passes unit and integration tests, handles invalid input, contains no embedded secrets, produces reproducible builds, and includes a short demonstration and lessons-learned report.

#### Lesson 84 Quiz and Answers

- **Q:** What makes a good capstone scope?  
  **A:** Several complete workflows small enough to finish and test thoroughly.

- **Q:** Which boundaries are required?  
  **A:** Domain, application, interface, and infrastructure.

- **Q:** Which quality evidence is required?  
  **A:** Unit, integration, end-to-end, security, accessibility, performance, and failure tests.

- **Q:** What makes delivery reproducible?  
  **A:** Pinned inputs, automated gates, one traceable artifact, and documented deployment/rollback.

- **Q:** What proves final mastery?  
  **A:** A clean build, passing tests, safe failure handling, authorization, traceability, documentation, and successful demonstration.

## 84-Lesson Completion Method

  - Type every example instead of copying it blindly.

  - Predict the output before running the program.

  - Change at least one value, condition, or function in every lesson.

  - Keep one .lumex practice file and one test file for each lesson.

  - Do not mark a module complete until its project runs, formats, and passes tests.

  - Use the diagnostics as learning material and record recurring mistakes.

  - Complete Lesson 84 only after all eleven earlier module projects are retained in the final repository.
