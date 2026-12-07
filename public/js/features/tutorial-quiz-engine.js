function seededShuffle(items, seed) {
    const result = items.slice();
    let state = Math.abs(Number(seed) || 1) * 2654435761 % 2147483647;
    for (let i = result.length - 1; i > 0; i--) {
        state = (state * 48271) % 2147483647;
        const j = state % (i + 1);
        [result[i], result[j]] = [result[j], result[i]];
    }
    return result;
}

function makeQuiz(question, options, answer, hint, detail) {
    return { question, options, answer, hint, detail };
}

const LESSON_QUIZ_CACHE = {};

function baseStepQuiz(lesson, step, index) {
    const extraQuiz = typeof EXTRA_LESSON_QUIZZES !== 'undefined' ? EXTRA_LESSON_QUIZZES[lesson.id]?.[index] : null;
    if (extraQuiz) return extraQuiz;
    const hay = `${step} ${lesson.code || ''}`.toLowerCase();
    const curriculumQuestion = curriculumQuiz(lesson, step, index);
    if (curriculumQuestion) return curriculumQuestion;
    const quizRules = [
        { re: /inventor|md\. shahidul islam|2026/, quiz: () => makeQuiz('Who created Lumex and in which year?', ['Md. Shahidul Islam in 2026', 'A team of browser makers in 2010', 'The Rust compiler team in 2015', 'An unnamed author in 1999'], 0, 'The tutorial names the inventor and the year.', 'Lumex was created by Md. Shahidul Islam in 2026.') },
        { re: /purpose|modern|easy development|easiest syntax|nice indentation/, quiz: () => makeQuiz('What is the main purpose of Lumex syntax?', ['Easy development with short, readable code', 'To hide all types from the compiler', 'To make indentation meaningless', 'To require a different language per target'], 0, 'Think about fewer lines and clear blocks.', 'Lumex is modern, easy to read, indent and compile.') },
        { re: /all-in-one|all in one|code once|run everywhere/, quiz: () => makeQuiz('What does code once, run everywhere mean here?', ['One Lumex source can serve several targets', 'Every app must run on every device at once', 'The compiler has only one stage', 'Only one file can exist in a project'], 0, 'Target choice changes the build, not the language.', 'All-in-one means one language covers many kinds of software and targets.') },
        { re: /major platforms|android|ios|macos|windows|linux|harmonyos|embedded iot/, quiz: () => makeQuiz('Which set lists major Lumex targets?', ['Android, iOS, macOS, Windows, Linux, HarmonyOS, embedded IoT and web', 'Only Android and iOS', 'Only web browsers', 'Only embedded sensors'], 0, 'The platform list includes phones, desktops, HarmonyOS, IoT and web.', 'The target selector prepares the same source for the chosen platform.') },
        { re: /ai\/ml|ai models?|server|database engine|web3/, quiz: () => makeQuiz('Which domain group is covered by Lumex built-ins?', ['AI/ML, AI models, servers, database engines and Web3', 'Only text editors', 'Only image files', 'Only operating-system images'], 0, 'These are listed as all-in-one language domains.', 'The same typed calls cover AI, server, database and Web3 work.') },
        { re: /operating systems?|game engine|games?|ar\/vr/, quiz: () => makeQuiz('How does Lumex support game engines and AR/VR?', ['With typed state, widgets, 2D/3D assets and a measured frame budget', 'By generating a new operating system from source', 'By removing all rendering code', 'By using untyped markup strings'], 0, 'Think about state, widgets and frame_time_us.', 'OS targets host apps; game and AR/VR scenes use typed rendering inside the frame budget.') },
        { re: /2d\/3d|design|typed widgets/, quiz: () => makeQuiz('What makes Lumex design typed?', ['Widgets are calls with checked properties', 'Colors are chosen randomly', 'Design is stored only as a screenshot', 'The emulator ignores types'], 0, 'Look for widget calls instead of raw markup.', 'Typed widgets let the compiler check properties before rendering.') },
        { re: /fastest|less code|fewer code lines|speed/, quiz: () => makeQuiz('How does Lumex support fast development with less code?', ['Short built-ins, typed values and measured frame time', 'Long boilerplate files', 'Removing the compiler', 'Writing each target in a new language'], 0, 'The tutorial mentions fewer lines and frame_time_us.', 'Lumex aims for short source plus predictable runtime.') },
        { re: /where you use|phone.*web|desktop.*devices|application/, quiz: () => makeQuiz('Which list shows places Lumex apps can run?', ['Phone, web, desktop and devices', 'Only inside a Rust file', 'Only in a terminal box', 'Only as a picture'], 0, 'Think about the word “target”.', 'One Lumex source can be prepared for many targets.') },
        { re: /advantage|benefit|why lumex helps|one language|typed code|many targets/, quiz: () => makeQuiz('What is one advantage of typed Lumex code?', ['The computer can check value labels before running', 'It removes all brackets', 'It makes files shorter automatically', 'It needs no SDK'], 0, 'A label such as String or Int helps the checker.', 'Typed code makes the program easier to trust.') },
        { re: /main function|public main|entry point/, quiz: () => makeQuiz('Which function starts a Lumex program?', ['main', 'start', 'run', 'begin'], 0, 'The runtime looks for one special name.', 'fn main is the Edition 2.0 entry point.') },
        { re: /print|prints a message/, quiz: () => makeQuiz('Which built-in writes a message to the terminal?', ['print', 'str', 'list_len', 'Colors.indigo'], 0, 'Edition 2.0 uses the unprefixed library name.', 'print displays the text you pass to it.') },
        { re: /str|str\(|joins a number/, quiz: () => makeQuiz('Why use str before joining a number to text?', ['It changes the number into text first', 'It makes the number bigger', 'It closes the program', 'It creates a widget'], 0, 'The plus sign joins text with text.', 'str is the Edition 2.0 bridge from number to text.') },
        { re: /built-in symbols|symbol catalog/, quiz: () => makeQuiz('Where can you search for every ready-made symbol?', ['The Language reference panel', 'The widget colour picker', 'The lesson score pill', 'The terminal only'], 0, 'The SDK publishes one authoritative catalog.', 'Use the catalog instead of guessing a name.') },
        { re: /let keeps|safe from accidental change/, quiz: () => makeQuiz('What happens if you try to reassign a let binding?', ['The compiler reports an error', 'The value changes quietly', 'A widget appears', 'The program starts twice'], 0, 'let means the value is named once.', 'A let binding protects you from accidental change.') },
        { re: /var holds|allowed to change|state holds/, quiz: () => makeQuiz('Which keyword creates a binding you may reassign?', ['var', 'let', 'const', 'Void'], 0, 'Edition 2.0 uses one keyword for mutable values.', 'var is the mutable form.') },
        { re: /\b(?:const|let)\b.*immutable|immutable.*\b(?:const|let)\b/, quiz: () => makeQuiz('Which keyword declares an immutable local binding?', ['const', 'let', 'mut', 'var'], 0, 'Immutable means it cannot be reassigned. Which binding form says that?', 'const names a fixed value; let names an immutable local; var is mutable.') },
        { re: /\bvar\b.*mutable|mutable.*\bvar\b|\bstate\b.*mutable|persist/, quiz: () => makeQuiz('Which keyword creates a mutable binding?', ['var', 'let', 'const', 'final'], 0, 'Look for the binding form that can be reassigned.', 'var is Lumex’s Edition 2.0 mutable binding.') },
        { re: /guard|early return|validate/, quiz: () => makeQuiz('Why does a guard return early?', ['To reject invalid input before doing real work', 'To start a new thread', 'To create a widget', 'To import a module'], 0, 'Think about which path should run when input is invalid.', 'An early return keeps the successful path flat.') },
        { re: /recursive|factorial|base case/, quiz: () => makeQuiz('What stops a recursive function from calling forever?', ['A base case', 'A while loop', 'A channel', 'A color constant'], 0, 'Which branch returns without calling the function again?', 'The base case returns directly and unwinds the call chain.') },
        { re: /closure|captur|higher-order|callback|list_map/, quiz: () => makeQuiz('What does list_map do with a closure?', ['Applies it to every item and returns a new list', 'Deletes the original list', 'Opens a WebSocket', 'Compiles to a binary'], 0, 'The callback transforms one item at a time.', 'list_map preserves the input and builds a transformed result.') },
        { re: /spawn|worker|channel|concurren|await/, quiz: () => makeQuiz('Which call starts a concurrent task in Lumex?', ['spawn', 'let', 'return', 'Colors.red'], 0, 'Which built-in hands work to the runtime?', 'spawn schedules work; channels move results back.') },
        { re: /mutex/, quiz: () => makeQuiz('What is a mutex used for?', ['Protecting a small shared critical section', 'Rendering a button', 'Parsing JSON', 'Increasing font size'], 0, 'Look for the call that wraps shared state access.', 'mutex_lock and mutex_unlock bracket the critical section.') },
        { re: /arena|gc-free/, quiz: () => makeQuiz('Why reset an arena?', ['To recycle memory without a GC pause', 'To close a socket', 'To change the compile target', 'To render text'], 0, 'Arena memory is reused in blocks.', 'arena_reset makes the block available again deterministically.') },
        { re: /frame budget|frame_time|ui_commit|240hz/, quiz: () => makeQuiz('What is the 4166µs frame budget for?', ['One frame at 240Hz', 'One database transaction', 'One network request', 'One compiler pass'], 0, '240 frames per second leaves about 4.16ms per frame.', 'ui_commit publishes one coherent frame inside that budget.') },
        { re: /db_tx|transaction|tx_commit/, quiz: () => makeQuiz('What does a database transaction guarantee here?', ['Writes commit together or roll back together', 'Faster text rendering', 'Automatic UI animation', 'A new WebSocket'], 0, 'Think about validation failure halfway through a write.', 'tx_commit ends the group; failure leaves no partial record.') },
        { re: /cache|ttl/, quiz: () => makeQuiz('What happens on a cache hit?', ['The cached value is returned without calling the API', 'The API is always called', 'The app exits', 'The record is deleted'], 0, 'Check the branch before http_get.', 'Cache-aside returns the stored value when it is still valid.') },
        { re: /bearer|auth|401/, quiz: () => makeQuiz('Which response status is returned when Bearer auth is missing?', ['401', '200', '302', '500'], 0, 'This is an authentication failure, not a server crash.', 'The handler calls resp_status(res, 401) and returns a JSON error.') },
        { re: /websocket|broadcast|enqueue/, quiz: () => makeQuiz('Which call defers slow work to a background queue?', ['job_q_enqueue', 'ws_send', 'print', 'list_get'], 0, 'WebSocket sends live events; something else queues the slow work.', 'job_q_enqueue adds the payload for later processing.') },
        { re: /cosine|embedding|vector|rag/, quiz: () => makeQuiz('What does vector search return for RAG?', ['The closest matching chunk IDs', 'A compiled binary', 'A widget descriptor', 'A file handle'], 0, 'The index compares embedding similarity.', 'Those IDs are used to assemble the grounded context list.') },
        { re: /softmax|argmax|model_infer/, quiz: () => makeQuiz('What does argmax select after softmax?', ['The highest-probability class', 'The longest token', 'The first list item', 'The darkest color'], 0, 'Softmax produces probabilities; argmax picks the largest.', 'The index is mapped back to a label.') },
        { re: /platform|harmony|others|iot|adc|mqtt/, quiz: () => makeQuiz('How does one Lumex source support custom targets?', ['Branch on the target name and call platform_init', 'Write a separate Rust app', 'Change the file extension', 'Disable the compiler'], 0, 'The custom target is handled by an explicit guard.', 'platform_init receives “others:<custom>” for that case.') },
        { re: /aes|hmac|encrypt|sign|ed25519/, quiz: () => makeQuiz('What does HMAC add to encrypted ciphertext?', ['An authenticity tag', 'A larger font', 'A faster loop', 'A new list'], 0, 'Encryption hides data; a MAC proves it was not changed.', 'The result is cipher_hex plus a signature.') },
        { re: /path_is_safe|url_is_safe|ssrf|redact|rate_allow/, quiz: () => makeQuiz('What should happen before using untrusted input?', ['Validate it with a guard and exit on failure', 'Log it and continue anyway', 'Convert it to a widget', 'Skip compilation'], 0, 'Security checks run before filesystem or network access.', 'The guard emits an audit event when it rejects input.') },
        { re: /signal|computed|effect|snapshot|undo|batch/, quiz: () => makeQuiz('Which primitive derives a value that updates automatically?', ['computed', 'signal', 'state', 'let'], 0, 'One holds a source value; the other derives from it.', 'computed_new creates a derived reactive value.') },
        { re: /listview|recycle|view_width|splitrow|gridview/, quiz: () => makeQuiz('Which call reads the current viewport width?', ['view_width()', 'list_len()', 'str_len()', 'frame_time_us()'], 0, 'Adaptive layouts branch on a measured width.', 'The returned dp value selects the wide or compact branch.') },
        { re: /drawer|dialog|modal|tabs|form/, quiz: () => makeQuiz('What kind of value does a widget call produce in the interpreter?', ['A widget descriptor string', 'A raw pointer', 'A floating point number', 'A module path'], 0, 'Compile a widget call and read execution_output.', 'The descriptor is an XML-like tag such as <Button />.') },
        { re: /color|swatch|shade/, quiz: () => makeQuiz('Which expression selects a specific shade of a color?', ['Colors.red.shade500', 'Colors.red[500px]', 'Color.red.500', 'shade(Colors.red)'], 0, 'Catalog shades are members of the color constant.', 'Indexed aliases such as Colors.red[500] are also supported by the reference.') },
        { re: /icon|icons\./, quiz: () => makeQuiz('Where do canonical material icon names come from?', ['Icons.* constants', 'Ordinary string literals', 'File paths', 'Compiler flags'], 0, 'Type Icons. in the editor to see completions.', 'Icons.home and Icons.favorite are typed constants.') },
        { re: /test|assert_eq/, quiz: () => makeQuiz('Which assertion checks that two values are equal?', ['assert_eq', 'log_warn', 'trace_span', 'list_push'], 0, 'The name tells you the comparison.', 'assert_eq(actual, expected, "message") passes only when they match.') },
        { re: /lexer|lex_string|parser|parse_tokens|ast/, quiz: () => makeQuiz('What does the parser build from tokens?', ['An abstract syntax tree', 'A native binary', 'A WebSocket frame', 'A color palette'], 0, 'The lexer emits tokens; the next stage groups them.', 'The AST is then type-checked and lowered.') },
        { re: /lsp|hover|completion/, quiz: () => makeQuiz('Which IDE feature shows a symbol signature on hover?', ['LSP hover', 'Terminal', 'Device pack', 'Emulator camera'], 0, 'The editor queries the language server.', 'Completions and diagnostics come from the same analysis.') },
        { re: /cli|lumex install|lumex check|shortcut/, quiz: () => makeQuiz('Which command validates a .lumex file without building it?', ['lumex check', 'lumex build', 'lumex clean', 'lumex run'], 0, 'Validation is the lightest compiler command.', 'lumex check lexes, parses and type-checks the source.') }
    ];
    const rule = quizRules.find(item => item.re.test(hay));
    if (rule) return rule.quiz();

    const lines = String(lesson.code || '').split(/\r?\n/).map(line => line.trim()).filter(line => line && !/^\/\//.test(line));
    const correct = codeLinesForStep(lesson, step, index).map(line => line.trim()).find(line => line && !/^\/\//.test(line)) || lines[0] || 'fn main() -> Void { }';
    const pool = seededShuffle(lines.filter(line => line !== correct && line.length > 8), index + lesson.id.length + 7).slice(0, 3);
    const options = seededShuffle([correct, ...pool], index + lesson.id.length + 19);
    return makeQuiz(
        `Which line implements this step: “${String(step || '').trim()}”?`,
        options,
        Math.max(0, options.indexOf(correct)),
        `Look for the code that mentions “${stepKeywords(step)[0] || 'the declaration'}”.`,
        'The correct line is taken directly from this lesson’s source.'
    );
}

function uniqueQuizFor(lesson, index, seen) {
    const title = lesson.titles?.en || lesson.id;
    for (let salt = index * 7 + 5; salt < index * 7 + 95; salt += 1) {
        const quiz = minimumQuizFor(title, salt);
        if (!seen.has(quiz.question)) return quiz;
    }
    return makeQuiz(
        `Quick check ${index + 1} for ${title}: which action confirms the lesson works?`,
        ['Compile and inspect the result', 'Close the lesson without saving', 'Remove every type annotation', 'Rename the file only'],
        0,
        'Use the build and output panels to verify the lesson.',
        'A clean compile and the expected output confirm the change.'
    );
}

function lessonQuizzes(lesson) {
    if (!LESSON_QUIZ_CACHE[lesson.id]) {
        const seen = new Set();
        LESSON_QUIZ_CACHE[lesson.id] = (Array.isArray(lesson.steps) ? lesson.steps : []).map((step, index) => {
            const quiz = seen.has(baseStepQuiz(lesson, step, index).question)
                ? uniqueQuizFor(lesson, index, seen)
                : baseStepQuiz(lesson, step, index);
            seen.add(quiz.question);
            return quiz;
        });
    }
    return LESSON_QUIZ_CACHE[lesson.id];
}

function stepQuiz(lesson, step, index) {
    return lessonQuizzes(lesson)[index] || baseStepQuiz(lesson, step, index);
}
