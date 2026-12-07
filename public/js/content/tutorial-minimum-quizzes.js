const MIN_LESSON_QUIZZES = 8;
const PROJECT_LESSON_QUIZZES = 10;
const EXTRA_LESSON_QUIZZES = {};

function lessonQuizTarget(lesson) {
    if (typeof lumexRequiredQuizCount === 'function') return lumexRequiredQuizCount(lesson);
    const id = String(lesson?.id || '');
    const title = String(lesson?.titles?.en || '');
    return /capstone|project|certification/i.test(title) || /^c12_/.test(id)
        ? PROJECT_LESSON_QUIZZES
        : MIN_LESSON_QUIZZES;
}

function minimumQuizFor(title, variant) {
    const questions = [
        {
            question: `In "${title}", which function is the program entry point?`,
            options: ['fn main()', 'fn start()', 'fn run()', 'fn begin()'],
            answer: 0,
            hint: 'Edition 2.0 declares functions with fn, including main.',
            detail: 'The runtime calls fn main() first.'
        },
        {
            question: `In "${title}", which keyword declares a compile-time constant?`,
            options: ['const', 'let', 'var', 'dynamic'],
            answer: 0,
            hint: 'One binding form names a fixed value for the compiler.',
            detail: 'const creates an immutable, compiler-visible value.'
        },
        {
            question: `In "${title}", which keyword declares a binding you may reassign?`,
            options: ['var', 'let', 'const', 'final'],
            answer: 0,
            hint: 'Edition 2.0 uses var for changeable values.',
            detail: 'var creates a mutable binding that can be reassigned.'
        },
        {
            question: `In "${title}", which built-in writes a message to the terminal?`,
            options: ['print("...")', 'list_len(...)', 'Colors.indigo', 'str(7)'],
            answer: 0,
            hint: 'The Edition 2.0 library call drops the lx_ prefix.',
            detail: 'print displays the text you pass to it.'
        },
        {
            question: `After editing "${title}", what should you do to verify the change?`,
            options: ['Compile and read the terminal output', 'Close the editor without running', 'Delete the type annotations', 'Rename the lesson file only'],
            answer: 0,
            hint: 'The playground has a compile action and a result panel.',
            detail: 'Compiling surfaces errors and shows the produced output.'
        },
        {
            question: `In "${title}", which keyword sends a value back from a function?`,
            options: ['return', 'break', 'continue', 'yield'],
            answer: 0,
            hint: 'The function finishes and hands one value to its caller.',
            detail: 'return exits the function with its result.'
        },
        {
            question: `In "${title}", which built-in turns a number into text?`,
            options: ['str(...)', 'str_to_int(...)', 'list_push(...)', 'map_get(...)'],
            answer: 0,
            hint: 'Use the Edition 2.0 bridge from a numeric value to a String.',
            detail: 'str makes a number safe to join with text.'
        },
        {
            question: `In "${title}", which built-in counts items in a list?`,
            options: ['list_len(...)', 'list_get(...)', 'str_trim(...)', 'math_sqrt(...)'],
            answer: 0,
            hint: 'Look for the collection helper that reports a size.',
            detail: 'list_len returns the number of elements in a list.'
        },
        {
            question: `In "${title}", which compiler stage builds an AST from tokens?`,
            options: ['parse_tokens', 'lex_string', 'emit_llvm_mlir', 'strip_binary'],
            answer: 0,
            hint: 'The lexer emits tokens; the next stage groups them.',
            detail: 'parse_tokens produces the abstract syntax tree.'
        },
        {
            question: `In "${title}", which call publishes one coherent UI frame?`,
            options: ['ui_commit(...)', 'file_close(...)', 'chan_new(...)', 'log_warn(...)'],
            answer: 0,
            hint: 'The renderer publishes a completed frame in one step.',
            detail: 'ui_commit sends the prepared frame to the target.'
        },
        {
            question: `In "${title}", which guard blocks an unsafe file path?`,
            options: ['path_is_safe(...)', 'url_is_safe(...)', 'rate_allow(...)', 'redact_secret(...)'],
            answer: 0,
            hint: 'Check the path before reading or writing a file.',
            detail: 'path_is_safe rejects traversal and unsafe paths.'
        },
        {
            question: `In "${title}", which built-in measures the current frame budget?`,
            options: ['frame_time_us()', 'list_len(...)', 'str_len(...)', 'map_get(...)'],
            answer: 0,
            hint: 'The SDK reports elapsed time in microseconds.',
            detail: 'frame_time_us helps keep rendering inside the frame budget.'
        }
    ];
    return questions[variant % questions.length];
}

function ensureMinimumLessonQuizzes() {
    fullTutorials.forEach(lesson => {
        if (!Array.isArray(lesson.steps)) lesson.steps = [];
        const title = lesson.titles?.en || lesson.id;
        EXTRA_LESSON_QUIZZES[lesson.id] = EXTRA_LESSON_QUIZZES[lesson.id] || {};
        const target = lessonQuizTarget(lesson);
        while (lesson.steps.length < target) {
            const index = lesson.steps.length;
            EXTRA_LESSON_QUIZZES[lesson.id][index] = minimumQuizFor(title, index);
            lesson.steps.push(`Quick check ${index + 1} · ${title}`);
        }
    });
}

ensureMinimumLessonQuizzes();
