const padReferenceLabel = (label, width = 46) => String(label).padEnd(width, ' ');
const VARIABLE_REFERENCE = [
    'Lumex Edition 2.0 bindings and variable forms',
    '==============================================',
    'pub      exported declaration (function, screen)',
    'const    compile-time constant; cannot be reassigned',
    'let      immutable local binding; cannot be reassigned',
    'var      mutable binding; can be reassigned',
    'store    groups typed state fields',
    'view     derived UI view over store state (target extension)',
    '',
    'Rules',
    '-----',
    '- Source files use .lumex; compiled bundles use .lumexb',
    '- Always write the type after the name: const total: Int = 0',
    '- Use indentation-only blocks with 4 spaces per level; no braces delimit code',
    '- Use var only when the value changes; prefer const or let otherwise',
    '- Block scope follows indentation; store fields persist across UI commits',
    '- Names allow snake_case and camelCase, not PascalCase for locals',
    '- return returns a value from a function; Void functions may use return as a guard',
    '',
    'Compiler-verified aliases',
    '-------------------------',
    'const/let -> immutable binding, var -> mutable binding, state -> store field, fn -> function, pub -> module visibility',
    '',
    'Examples',
    '--------',
    'const app_name: String = "Lumex"',
    'let local_count: Int = 2',
    'var retry_count: Int = 0',
    'store AppStore',
    '    var ready: Bool = false'
].join('\n');

const TYPE_REFERENCE = [
    'Lumex Edition 2.0 data types',
    '=============================',
    'Canonical type          Compiler-verified spelling',
    'Integer                 Int (width-specific names are legacy aliases)',
    'Float                   Float (width-specific names are legacy aliases)',
    'Boolean                 Bool (bitflag is a legacy alias)',
    'Text                    String (str legacy alias)',
    'No value                Void (void legacy alias)',
    '',
    'Composite forms',
    '----------------',
    'Array<T, N>     fixed-size array (experimental in this SDK)',
    'List<T>         ordered list',
    'Map<K, V>       keyed map (string keys verified)',
    'Result<T, E>    recoverable error (experimental in this SDK)',
    'Tensor<Float>   numeric tensor (experimental in this SDK)',
    'T?              optional value',
    'Task<T>         async task value',
    'Chan<T>         channel value',
    'class Name      record/OOP declaration',
    'enum Name       tagged union declaration',
    '',
    'Icon and color constants are typed strings in the compiler:',
    'Icons.home             -> "Icons.home"',
    'Colors.red.shade500    -> "Colors.red.shade500"'
].join('\n');

const FUNCTION_FORM_REFERENCE = [
    'Lumex Edition 2.0 function forms',
    '================================',
    'fn name(a: Int) -> Int                 typed function',
    '    return a + 1',
    '',
    'fn helper() -> Void                    Void function',
    '    return',
    '',
    'fn square(x: Int) -> Int               named function',
    '    return x * x',
    '',
    'fn factorial(n: Int) -> Int            recursion',
    '    return n * factorial(n - 1)',
    '',
    'quantum fn bell_demo() -> Int          experimental target extension',
    '    return 0',
    '',
    'The Complete SDK reference below lists the historical 1,200-symbol catalog.',
    'The v11 catalog is background only; verify current support in DECISIONS.md.'
].join('\n');

function buildColorReference() {
    const catalog = window.LUMEX_WIDGET_CATALOG || {};
    const colors = catalog.materialColors || catalog.material_colors || {};
    const lines = [
        'All Lumex color constants',
        '========================',
        'Canonical Colors.* constants and indexed shade aliases',
        ''
    ];
    (colors.colors || []).slice().sort((a, b) => String(a.lumexConstant).localeCompare(String(b.lumexConstant))).forEach(color => {
        lines.push(`${padReferenceLabel(color.lumexConstant)}${color.hex || ''}  simple`);
    });
    lines.push('', 'Swatches and shades', '-------------------');
    (colors.swatches || []).slice().sort((a, b) => String(a.lumexConstant).localeCompare(String(b.lumexConstant))).forEach(swatch => {
        lines.push(`${padReferenceLabel(swatch.lumexConstant)}${swatch.baseHex || ''}  swatch base`);
        (swatch.shades || []).forEach(shade => {
            lines.push(`${padReferenceLabel(shade.lumexConstant)}${shade.hex || ''}  alias ${shade.indexExpression || ''}`);
        });
    });
    lines.push('', `Total: ${(colors.colors || []).length + (colors.swatches || []).length + (colors.swatches || []).reduce((total, swatch) => total + (swatch.shades || []).length, 0)} canonical constants`);
    return lines.join('\n');
}

function buildIconReference() {
    const catalog = window.LUMEX_WIDGET_CATALOG || {};
    const icons = catalog.materialIcons || catalog.material_icons || {};
    const lines = [
        'All Lumex icon constants',
        '========================',
        'Type Icons. in the editor and press Ctrl+Space for completion',
        ''
    ];
    for (const style of ['filled', 'outlined', 'rounded', 'sharp']) {
        const group = (icons.icons || []).filter(icon => icon.style === style).sort((a, b) => String(a.lumexConstant).localeCompare(String(b.lumexConstant)));
        lines.push('', style.toUpperCase(), '-'.repeat(style.length));
        group.forEach(icon => lines.push(`${padReferenceLabel(icon.lumexConstant, 44)}${icon.codepointHex || ''}  ${icon.label || ''}`.trimEnd()));
    }
    lines.push('', `Total: ${(icons.icons || []).length} icons`);
    return lines.join('\n');
}
