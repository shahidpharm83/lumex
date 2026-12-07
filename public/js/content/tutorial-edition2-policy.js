const LUMEX_EDITION2_PROFILE = Object.freeze({
  edition: '2.0',
  sourceExtension: '.lumex',
  bundleExtension: '.lumexb',
  indentation: '4 spaces per level; indentation-only code blocks, no braces',
  moduleSyntax: 'module <name> / import <path>',
  bindings: 'typed const (immutable), let (immutable local), var (mutable)',
  functions: 'fn name(...) -> Type with explicit return',
  coreTypes: ['Int', 'Float', 'Bool', 'String', 'Array<T, N>', 'List<T>', 'Map<K, V>', 'Result<T, E>', 'Tensor<Float>', 'T?'],
  compilerVerifiedSubset: ['Int', 'Float', 'Bool', 'String', 'Void', 'List<T>', 'Map<String, T>', 'T? / null / ??', 'class as field-only record alias', 'const / let', 'var', 'fn / return', 'store/screen/ui declaration overlays'],
  legacyForms: ['pubx', 'public', 'fnx', 'fixv', 'mutv', 'giv', 'pullx', 'pull', 'use', '@', '$', 'lx_* library prefixes', 'log_info', 'struct for OOP', 'str', 'bitflag'],
  experimental: ['quantum', 'adaptive', 'web3', 'model/train/infer', 'tx/insert', 'Result<T, E>', 'Tensor<Float>']
});

const LUMEX_BOOK_PLAN = Object.freeze([
  { book: 'Volume 1', range: '1-28', focus: 'Core syntax, types, collections, functions and state' },
  { book: 'Volume 2', range: '29-56', focus: 'OOP, errors, concurrency, libraries and cross-platform UI' },
  { book: 'Volume 3', range: '57-84', focus: 'Domain engines, frameworks, compiler internals and practice' },
  { book: 'Function Adventure Book', range: '10 examples per function', focus: 'Goal, complete .lumex, expected output, explanation, common mistake, modification challenge' },
  { book: 'Teacher & Parent Guide', range: 'All lessons', focus: 'Explanations, checks, practical tasks and progress tracking' }
]);

const LUMEX_FUNCTION_ADVENTURE_SCHEMA = Object.freeze({
  fields: ['goal', 'completeLumexSource', 'expectedOutput', 'explanation', 'commonMistake', 'modificationChallenge'],
  examplesPerFunction: 10,
  extension: '.lumex'
});

function lumexEdition2Indent(code) {
  let depth = 0;
  return String(code || '').split(/\r?\n/).map(line => {
    const trimmed = line.trim();
    if (!trimmed) return '';
    const stripped = trimmed.replace(/"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'/g, '');
    const leadingCloses = (stripped.match(/^\}+/) || [''])[0].length;
    const indentDepth = Math.max(0, depth - leadingCloses);
    const opens = (stripped.match(/\{/g) || []).length;
    const closes = (stripped.match(/\}/g) || []).length;
    depth = Math.max(0, depth + opens - closes);
    return `${'    '.repeat(indentDepth)}${trimmed}`;
  }).join('\n');
}

function lumexEdition2Code(code) {
  let text = String(code || '').replace(/\r\n/g, '\n').replace(/\r/g, '\n');
  text = text
    .replace(/\bpubx\s+fnx\b/g, 'fn')
    .replace(/\bpub\s+fn\b/g, 'fn')
    .replace(/\bfnx\b/g, 'fn')
    .replace(/\bpubx\s+lx_store\b/g, 'store')
    .replace(/\bpub\s+store\b/g, 'store')
    .replace(/\bpubx\s+lx_ui_screen\b/g, 'screen')
    .replace(/\bpub\s+screen\b/g, 'screen')
    .replace(/\bpubx\s+lx_comp\b|\bpubx\s+lx_model\b|\bpubx\s+lx_contract\b/g, 'class')
    .replace(/\bpub\s+struct\b|\bpub\s+contract\b|\bstruct\b/g, 'class')
    .replace(/\blx_keep_state\s+/g, '')
    .replace(/\bfixv\b/g, 'const')
    .replace(/\bmutv\b/g, 'var')
    .replace(/\bgiv\b/g, 'return')
    .replace(/\bpullx\s*\{/g, 'import {')
    .replace(/\bpull\b/g, 'import')
    .replace(/\buse\b/g, 'import')
    .replace(/\bpubx\b/g, 'public')
    .replace(/\bpub\b/g, 'public')
    .replace(/\b(?:lx_print|lx_console_log|lx_log_info|log_info)\s*\(/g, 'print(')
    .replace(/\b(?:int_to_str|lx_str)\s*\(/g, 'str(')
    .replace(/\blx_list</g, 'List<')
    .replace(/\blist</g, 'List<')
    .replace(/\blx_map</g, 'Map<')
    .replace(/\bmap</g, 'Map<')
    .replace(/\b(?:lx_u32|u32|lx_u64|u64|lx_i32|i32|lx_i64|i64|lx_i16|i16|lx_u16|u16|lx_u8|u8|lx_i8|i8)\b/g, 'Int')
    .replace(/\b(?:lx_f32|f32|lx_f64|f64)\b/g, 'Float')
    .replace(/\b(?:lx_str|str)\b(?!\s*\()/g, 'String')
    .replace(/\b(?:lx_bool|bool|bitflag)\b/g, 'Bool')
    .replace(/\bvoid\b/g, 'Void')
    .replace(/(\))\s*:\s*([A-Za-z0-9_<>,? ]+?)\s*(\{)/g, '$1 -> $2 $3')
    .replace(/\s+@(?:pk|auto|index|unique)\b/g, '');
  const lines = text.split('\n');
  let braceDepth = 0;
  let storeStartDepth = null;
  const mapped = lines.map(line => {
    const stripped = line.replace(/"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'/g, '');
    const isStoreDecl = /^\s*(?:public\s+)?store\b/.test(stripped);
    const inStore = isStoreDecl || (storeStartDepth !== null && braceDepth >= storeStartDepth);
    const result = inStore ? line : line.replace(/\bstate\b/g, 'var');
    if (isStoreDecl && storeStartDepth === null) storeStartDepth = braceDepth + 1;
    braceDepth += (stripped.match(/\{/g) || []).length - (stripped.match(/\}/g) || []).length;
    if (storeStartDepth !== null && braceDepth < storeStartDepth) storeStartDepth = null;
    return result;
  });
  return lumexEdition2Indent(mapped.join('\n'));
}

function lumexVolumeForIndex(index) {
  const number = Number(index) + 1;
  if (number <= 28) return 'Volume 1';
  if (number <= 56) return 'Volume 2';
  if (number <= 84) return 'Volume 3';
  return 'Volume 3';
}

function lumexLessonType(lesson) {
  const id = String(lesson?.id || '');
  const title = String(lesson?.titles?.en || '');
  return /capstone|project|certification/i.test(title) || /^c12_/.test(id) ? 'project' : 'lesson';
}

function lumexRequiredQuizCount(lesson) {
  return lumexLessonType(lesson) === 'project' ? 10 : 8;
}

function applyLumexEdition2Policy() {
  if (typeof fullTutorials === 'undefined' || !Array.isArray(fullTutorials)) return;
  fullTutorials.forEach((lesson, index) => {
    const title = String(lesson?.titles?.en || lesson?.id || '');
    const hay = `${title} ${lesson?.summaries?.en || ''} ${lesson?.code || ''}`.toLowerCase();
    lesson.edition = '2.0';
    lesson.sourceExtension = '.lumex';
    lesson.bundleExtension = '.lumexb';
    lesson.sourceProfile = 'Edition 2.0 core subset';
    lesson.lessonNumber = index + 1;
    lesson.lessonType = lumexLessonType(lesson);
    lesson.requiredQuizCount = lumexRequiredQuizCount(lesson);
    lesson.practicalTask = lesson.practicalTask || `Change one value in ${lesson.id}.lumex, compile it, then compare the terminal output.`;
    lesson.books = [lumexVolumeForIndex(index)];
    if (/function|closure|recurs|callback|higher-order/i.test(title)) lesson.books.push('Function Adventure Book');
    if (/^00_/.test(String(lesson.id || ''))) lesson.books.push('Teacher & Parent Guide');
    lesson.book = lesson.books[0];
    lesson.experimental = /quantum|adaptive|web3|ar\/vr|model|train|infer|\btx\b|result<|tensor<|harmonyos|embedded|fs_(?:read|write)|\blex_string\b|\bparse_tokens\b|\bast_dump\b|\bcert_pin_check\b/.test(hay);
    if (!lesson.__edition2Applied) {
      const body = lumexEdition2Code(lesson.code);
      const modulePart = String(lesson.id || 'lesson').replace(/[^A-Za-z0-9_]/g, '_');
      const safeModule = /^[0-9]/.test(modulePart) ? `l${modulePart}` : modulePart;
      lesson.code = /^\s*module\s/.test(body) ? body : `module lessons.${safeModule}\n\n${body}`;
      lesson.__edition2Applied = true;
    }
    lesson.summaries = lesson.summaries || {};
    if (lesson.experimental && !String(lesson.summaries.en || '').includes('Experimental')) {
      lesson.summaries.en = `${lesson.summaries.en || title} Experimental/non-core in Edition 2.0; verify compiler support before using in production.`;
    }
  });
  window.LUMEX_EDITION2 = {
    profile: LUMEX_EDITION2_PROFILE,
    books: LUMEX_BOOK_PLAN,
    functionAdventure: LUMEX_FUNCTION_ADVENTURE_SCHEMA,
    lessons: fullTutorials.map(lesson => ({
      id: lesson.id,
      number: lesson.lessonNumber,
      book: lesson.book,
      books: lesson.books,
      lessonType: lesson.lessonType,
      requiredQuizCount: lesson.requiredQuizCount,
      experimental: lesson.experimental
    }))
  };
}

applyLumexEdition2Policy();
