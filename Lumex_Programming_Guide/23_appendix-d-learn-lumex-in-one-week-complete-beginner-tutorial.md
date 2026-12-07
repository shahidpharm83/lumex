# Appendix D: Learn Lumex in One Week - Complete Beginner Tutorial

**Who this is for:** A first-time learner, including a Class Five student, who can read simple English and use a keyboard.

**Goal:** In seven days, the learner will understand basic Lumex programs, variables, decisions, loops, collections, functions, simple error checking, and one small final project.

**Daily routine:** Study for 60-90 minutes. First read the idea, then type every example into a new **.lumex** file, run it, compare the result, fix mistakes, and finally change one value by yourself.

**Important:** Type the programs instead of copying them. Programming is learned by doing. If a keyword is not yet available in the installed Lumex SDK, the teacher should mark that activity as a learning model and use the nearest supported keyword.

> **Compiler compatibility:** This tutorial keeps the target-profile spellings for teaching (`1..=5`, method-style helpers, `Set`, indentation `match`). The current Rust core accepts exclusive ranges (`1..6`), positional calls, brace `lx_enum`/`match`, and `lx_list_append`/`lx_list_len`; see [DECISIONS.md §5](DECISIONS.md#5-compiler-core-compatibility-matrix). The concepts are unchanged; only the notation differs on the current SDK.

## Day 1 - Meet Lumex and Make the Computer Speak

**Today you learn:** files, print, text, numbers, comments, and simple calculations.

### Example 1: Hello, Lumex!

**Step 1:** Create a file named **day1_hello.lumex**. **Step 2:** Type the line below. **Step 3:** Run the file.

```
print("Hello, Lumex!")
```

**Expected output:** Hello, Lumex! **Why:** print shows information on the screen. Text is placed between quotation marks. **Try:** Change Lumex to your name.

### Example 2: Print Two Messages

**Step 1:** Put each instruction on its own line. **Step 2:** End each instruction with a new line. **Step 3:** Run the program.

```
print("I am learning.")
print("Programming is fun!")
```

**Expected output:** Two messages appear in order. **Common mistake:** Missing the closing quotation mark. **Try:** Add a third message.

### Example 3: Numbers and Addition

**Step 1:** Write two numbers with a plus sign. **Step 2:** Do not use quotation marks around numbers. **Step 3:** Run it.

```
print(7 + 5)
```

**Expected output:** 12. **Why:** Lumex calculates number expressions before printing them. **Try:** Test subtraction, multiplication, and division.

### Example 4: Text Is Different from a Number

```
print("7 + 5")
print(7 + 5)
```

**Expected output:** The first line shows 7 + 5; the second line shows 12. **Lesson:** Quotation marks mean text. No quotation marks means a calculation. **Try:** Predict the output before running.

### Example 5: Add a Helpful Comment

```
// This program greets my class.
print("Good morning, class!")
```

**Expected output:** Good morning, class! The comment is not printed. **Why:** A comment explains code to people. **Mini challenge:** Write a three-line greeting program with one comment.

## Day 2 - Put Information in Boxes: Variables and Types

**Today you learn:** let, var, const, names, text, whole numbers, decimals, and true/false values.

### Example 1: A Box Called name

```
let name = "Rafi"
print(name)
```

**Steps:** Create the name box, place text inside it, then print the box. **Expected output:** Rafi. **Try:** Use your own name.

### Example 2: A Changeable Score

```
var score = 10
score = score + 5
print(score)
```

**Steps:** Start at 10, add 5, save the new value, and print it. **Expected output:** 15. **Lesson:** var is used when a value needs to change.

### Example 3: A Value That Must Stay Fixed

```
const days_in_week = 7
print(days_in_week)
```

**Expected output:** 7. **Lesson:** const protects a fact that should not change. **Common mistake:** Trying to assign a new value to a constant.

### Example 4: Four Simple Types

```
let age: Int = 10
let height: Float = 1.42
let student: Bool = true
let city: String = "Mymensingh"
print(age)
print(height)
print(student)
print(city)
```

**Steps:** Read each type name, match it with its value, then run. **Expected output:** 10, 1.42, true, and Mymensingh. **Try:** Make four facts about yourself.

### Example 5: Calculate with Variables

```
let pencils = 6
let pens = 4
let total = pencils + pens
print(total)
```

**Expected output:** 10. **Think:** total depends on the other two boxes. **Mini challenge:** Add a variable for erasers.

## Day 3 - Let the Program Choose: if, else, and match

**Today you learn:** comparisons, conditions, and different paths.

### Example 1: Is the Score High Enough?

```
let score = 75
if score >= 50
    print("Pass")
```

**Steps:** Read the condition as a question: Is score at least 50? If yes, run the indented code below. **Expected output:** Pass.

### Example 2: Pass or Try Again

```
let score = 42
if score >= 50
    print("Pass")
else
    print("Try again")
```

**Expected output:** Try again. **Try:** Change 42 to 80 and run again.

### Example 3: Compare Two Numbers

```
let a = 9
let b = 6
if a > b
    print("a is bigger")
else
    print("b is bigger or equal")
```

**Expected output:** a is bigger. **Common mistake:** Using = when you mean a comparison. **Try:** Swap the values.

### Example 4: Three Choices

```
let marks = 85
if marks >= 80
    print("Excellent")
else if marks >= 50
    print("Good")
else
    print("Keep practicing")
```

**Expected output:** Excellent. **Steps:** Lumex checks from top to bottom and stops at the first true condition.

### Example 5: Choose by Day Number

```
let day = 2
match day
    1 => print("Sunday"),
    2 => print("Monday"),
    _ => print("Another day")
```

**Expected output:** Monday. **Lesson:** match is useful when one value can have several clear choices. **Mini challenge:** Add days 3 and 4.

## Day 4 - Repeat Work with Loops

**Today you learn:** for, while, counters, totals, and stopping safely.

### Example 1: Count from 1 to 5

```
for number in 1..=5
    print(number)
```

**Expected output:** 1, 2, 3, 4, 5. **Lesson:** The loop repeats once for every number in the range.

### Example 2: Say Hello Three Times

```
for turn in 1..=3
    print("Hello!")
```

**Expected output:** Hello! three times. **Try:** Print turn inside the loop.

### Example 3: Make a Running Total

```
var total = 0
for number in 1..=5
    total = total + number
print(total)
```

**Expected output:** 15. **Steps:** Start at zero, add each number, then print after the loop.

### Example 4: A while Countdown

```
var count = 3
while count > 0
    print(count)
    count = count - 1
print("Go!")
```

**Expected output:** 3, 2, 1, Go! **Safety rule:** Change count inside the loop, or the loop may never stop.

### Example 5: Print Only Even Numbers

```
for number in 1..=10
    if number % 2 == 0
        print(number)
```

**Expected output:** 2, 4, 6, 8, 10. **Lesson:** % gives the remainder. Even numbers leave remainder zero when divided by two.

## Day 5 - Keep Groups of Things: Lists, Sets, and Maps

> **Runtime note:** `Set` and `set_*` helpers are runtime extensions. If your compiler-core build does not expose them, use a `List` and remove duplicates manually; the other Day 5 examples use compiler-core `List` and `Map` values.

**Today you learn:** collections, indexing, iteration, adding values, and key-value pairs.

### Example 1: Make a List

```
let fruits = ["Mango", "Banana", "Guava"]
print(fruits)
```

**Expected output:** The three fruits. **Lesson:** A list keeps several values in order.

### Example 2: Read One List Item

```
let colors = ["Red", "Green", "Blue"]
print(colors[0])
```

**Expected output:** Red. **Important:** The first position is numbered 0, not 1. **Try:** Print Green.

### Example 3: Loop Through a List

```
let animals = ["Cat", "Dog", "Bird"]
for animal in animals
    print(animal)
```

**Expected output:** Cat, Dog, Bird. **Try:** Add Fish to the list.

### Example 4: Use a Set for Unique Values

```
let numbers = Set.from([1, 2, 2, 3])
print(numbers)
```

**Expected idea:** 1, 2, and 3, with the duplicate removed. **Lesson:** A set keeps unique values.

### Example 5: Use a Map Like a Tiny Dictionary

```
let marks = {"Rafi": 80, "Mina": 92}
print(marks["Mina"])
```

**Expected output:** 92. **Lesson:** A map connects a key with a value. **Mini challenge:** Add your name and mark.

## Day 6 - Build Reusable Helpers with fn Functions

**Today you learn:** function names, inputs, return values, and testing small pieces.

### Example 1: A Function with No Input

```
fn greet()
    print("Welcome!")
greet()
```

**Expected output:** Welcome! **Steps:** Define the function first, then call it by writing its name with parentheses.

### Example 2: A Function with One Input

```
fn greet(name: String)
    print("Hello, " + name)
greet("Mina")
```

**Expected output:** Hello, Mina. **Lesson:** name is a parameter, which receives information.

### Example 3: Return an Answer

```
fn add(a: Int, b: Int) -> Int
    return a + b
let answer = add(4, 6)
print(answer)
```

**Expected output:** 10. **Lesson:** -> Int tells us the function returns a whole number.

### Example 4: Check Whether a Number Is Even

```
fn is_even(number: Int) -> Bool
    return number % 2 == 0
print(is_even(8))
print(is_even(7))
```

**Expected output:** true, then false. **Try:** Test 100 and 101.

### Example 5: Find the Bigger Number

```
fn bigger(a: Int, b: Int) -> Int
    if a > b
        return a
    return b
print(bigger(12, 9))
```

**Expected output:** 12. **Mini challenge:** Write a smaller function that returns the lower number.

## Day 7 - Debug, Test, and Build a Mini Project

**Today you learn:** reading errors, checking inputs, testing expected results, and joining everything together.

### Example 1: Fix a Missing Quotation Mark

```
// Wrong: print("Hello)
// Correct:
print("Hello")
```

**Steps:** Read the error message, look at the marked line, check the indentation and paired quotation marks, fix one thing, and run again. **Expected output:** Hello.

### Example 2: Prevent a Bad Division

```
let total = 20
let people = 0
if people == 0
    print("People cannot be zero")
else
    print(total / people)
```

**Expected output:** People cannot be zero. **Lesson:** Check dangerous input before calculating.

### Example 3: Make a Tiny Test

```
fn square(number: Int) -> Int
    return number * number
let actual = square(4)
let expected = 16
if actual == expected
    print("Test passed")
else
    print("Test failed")
```

**Expected output:** Test passed. **Try:** Test square(5).

### Example 4: Quiz Project

```
let answer = 12
let correct = 7 + 5
if answer == correct
    print("Correct! You earned 1 point.")
else
    print("Not yet. The answer is 12.")
```

**Steps:** Store the learner answer, calculate the correct answer, compare them, and print helpful feedback. **Try:** Add two more questions.

### Example 5: Final Project - Student Result Helper

```
fn grade(mark: Int) -> String
    if mark >= 80
        return "Excellent"
    else if mark >= 50
        return "Pass"
    return "Practice more"
let names = ["Rafi", "Mina", "Toma"]
let marks = [72, 91, 44]
for index in 0..=2
    print(names[index])
    print(marks[index])
    print(grade(marks[index]))
```

**Expected output:** Each name, mark, and message. **What this uses:** variables, lists, a loop, a function, comparisons, and printing. **Final challenge:** Add two students and calculate the class total.

## One-Week Completion Checklist

- I can create and run a .lumex file.

- I can explain text, numbers, Bool, let, var, and const.

- I can use if, else, match, for, and while.

- I can use a list and explain why its first position is 0.

- I can write and call an fn function.

- I can read a simple error message and check paired keywords.

- I typed and ran at least 35 examples.

- I changed at least one thing in every example.

- I completed the Student Result Helper project.

## Simple Teacher or Parent Guide

- Do not correct every mistake immediately. Ask the learner to read the error and point to the line.

- Use short sessions with a five-minute break after every 25 minutes.

- Ask the learner to predict the output before pressing Run.

- Celebrate a fixed error as a success. Debugging is part of programming.

- At the end of each day, ask the learner to explain one example without looking at the guide.

## Seven-Day Review Questions

- Why does text use quotation marks?

- What is the difference between let, var, and const?

- When would you use if and else?

- Why must a while loop change its condition?

- What number identifies the first item in a list?

- What does a function help us avoid repeating?

- What steps should you take when a program shows an error?
