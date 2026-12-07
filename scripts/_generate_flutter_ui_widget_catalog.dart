import 'dart:convert';
import 'dart:io';

import 'package:analyzer/dart/analysis/utilities.dart';
import 'package:analyzer/dart/ast/ast.dart';
import 'package:analyzer/dart/ast/visitor.dart';

class ApiClass {
  ApiClass({
    required this.name,
    required this.declaration,
    required this.sourcePath,
    required this.library,
    required this.sourceText,
  });

  final String name;
  final ClassDeclaration declaration;
  final String sourcePath;
  final String library;
  final String sourceText;

  String? get parentName =>
      declaration.extendsClause?.superclass.name.lexeme;

  List<String> get mixinNames =>
      declaration.withClause?.mixinTypes.map((type) => type.name.lexeme).toList() ??
      const <String>[];
}

class ClassVisitor extends RecursiveAstVisitor<void> {
  final List<ClassDeclaration> classes = <ClassDeclaration>[];

  @override
  void visitClassDeclaration(ClassDeclaration node) {
    classes.add(node);
    super.visitClassDeclaration(node);
  }
}

String cleanDoc(String? source) {
  if (source == null || source.isEmpty) return '';
  final lines = source
      .split('\n')
      .map((line) => line
          .replaceFirst(RegExp(r'^\s*///?\s?'), '')
          .replaceFirst(RegExp(r'^\s*\* ?'), '')
          .replaceFirst(RegExp(r'\s*\*/$'), '')
          .trimRight())
      .toList();
  final text = lines.join('\n').trim();
  if (text.isEmpty) return '';
  return text.split(RegExp(r'\n\s*\n')).first.trim();
}

String docSource(AstNode node, String source) {
  if (node is AnnotatedNode && node.documentationComment != null) {
    return node.documentationComment!.toSource();
  }
  final offset = switch (node) {
    ClassDeclaration() => node.name.offset,
    ConstructorDeclaration() => node.name?.offset ?? node.returnType.offset,
    MethodDeclaration() => node.name.offset,
    FieldDeclaration() => node.fields.variables.first.name.offset,
    _ => node.offset,
  };
  final lines = source.substring(0, offset).split('\n');
  var index = lines.length - 2;
  while (index >= 0) {
    final line = lines[index].trim();
    if (line.isEmpty || line.startsWith('@')) {
      index--;
      continue;
    }
    break;
  }
  final comments = <String>[];
  while (index >= 0 && lines[index].trimLeft().startsWith('///')) {
    comments.insert(0, lines[index].trimLeft());
    index--;
  }
  if (comments.isNotEmpty) return comments.join('\n');
  return '';
}

CompilationUnit parseUnit(String content, String path) {
  return parseString(
    content: content,
    path: path,
    throwIfDiagnostics: false,
  ).unit;
}

String signatureForMethod(MethodDeclaration method) {
  final typeParameters = method.typeParameters?.toSource() ?? '';
  final name = method.isOperator ? 'operator ${method.name.lexeme}' : method.name.lexeme;
  final parameters = method.parameters?.toSource() ?? '()';
  final returnType = method.returnType == null
      ? ''
      : '${method.returnType!.toSource()} ';
  return '$returnType$name$typeParameters$parameters';
}

Map<String, dynamic> methodData(
  MethodDeclaration method,
  String className,
  String source,
) {
  return <String, dynamic>{
    'name': method.name.lexeme,
    'signature': signatureForMethod(method),
    'returnType': method.returnType?.toSource(),
    'parameters': method.parameters?.parameters
            .map((parameter) => parameter.toSource())
            .toList() ??
        <String>[],
    'declaredIn': className,
    'description': cleanDoc(docSource(method, source)),
  };
}

Map<String, dynamic> propertyData({
  required String name,
  required String? type,
  required String kind,
  required String className,
  required String description,
  required bool isStatic,
  required bool isFinal,
  required bool isLate,
}) {
  return <String, dynamic>{
    'name': name,
    'type': type,
    'kind': kind,
    'static': isStatic,
    'final': isFinal,
    'late': isLate,
    'declaredIn': className,
    if (description.isNotEmpty) 'description': description,
  };
}

Map<String, dynamic> constructorData(
  ConstructorDeclaration constructor,
  String className,
  String source,
) {
  final name = constructor.name == null
      ? className
      : '$className.${constructor.name!.lexeme}';
  final parameters = constructor.parameters.parameters
      .map((parameter) => parameter.toSource())
      .toList();
  final modifiers = <String>[
    if (constructor.externalKeyword != null) 'external',
    if (constructor.factoryKeyword != null) 'factory',
    if (constructor.constKeyword != null) 'const',
  ];
  return <String, dynamic>{
    'name': name,
    'kind': constructor.factoryKeyword != null ? 'factory' : 'generative',
    'const': constructor.constKeyword != null,
    'signature':
        '${modifiers.isEmpty ? '' : '${modifiers.join(' ')} '}$name${constructor.parameters.toSource()}',
    'parameters': parameters,
    if (constructor.redirectedConstructor != null)
      'redirectsTo': constructor.redirectedConstructor!.toSource(),
    'description': cleanDoc(docSource(constructor, source)),
  };
}

Map<String, dynamic> ownMembers(ApiClass apiClass) {
  final constructors = <Map<String, dynamic>>[];
  final properties = <Map<String, dynamic>>[];
  final methods = <Map<String, dynamic>>[];
  final operators = <Map<String, dynamic>>[];
  final staticMethods = <Map<String, dynamic>>[];

  for (final member in apiClass.declaration.members) {
    if (member is ConstructorDeclaration) {
      constructors.add(
          constructorData(member, apiClass.name, apiClass.sourceText));
    } else if (member is FieldDeclaration) {
      final type = member.fields.type?.toSource();
      final keyword = member.fields.keyword?.lexeme;
      for (final variable in member.fields.variables) {
        final name = variable.name.lexeme;
        if (name.startsWith('_')) continue;
        properties.add(propertyData(
          name: name,
          type: type,
          kind: 'field',
          className: apiClass.name,
          description: cleanDoc(docSource(member, apiClass.sourceText)),
          isStatic: member.isStatic,
          isFinal: keyword == 'final' || keyword == 'const',
          isLate: member.fields.lateKeyword != null,
        ));
      }
    } else if (member is MethodDeclaration) {
      final name = member.name.lexeme;
      if (name.startsWith('_')) continue;
      if (member.isGetter || member.isSetter) {
        final setterParameter = member.parameters?.parameters.isNotEmpty == true
            ? member.parameters!.parameters.first.toSource()
            : null;
        properties.add(propertyData(
          name: name,
          type: member.isGetter
              ? member.returnType?.toSource()
              : setterParameter?.replaceFirst(
                  RegExp(r'\s+[A-Za-z_$][\w$]*$'),
                  '',
                ),
          kind: member.isGetter ? 'getter' : 'setter',
          className: apiClass.name,
          description: cleanDoc(docSource(member, apiClass.sourceText)),
          isStatic: member.isStatic,
          isFinal: false,
          isLate: false,
        ));
      } else if (member.isOperator) {
        operators.add(methodData(member, apiClass.name, apiClass.sourceText));
      } else if (member.isStatic) {
        staticMethods.add(methodData(member, apiClass.name, apiClass.sourceText));
      } else {
        methods.add(methodData(member, apiClass.name, apiClass.sourceText));
      }
    }
  }

  constructors.sort((a, b) => (a['name'] as String).compareTo(b['name'] as String));
  properties.sort((a, b) => (a['name'] as String).compareTo(b['name'] as String));
  methods.sort((a, b) => (a['name'] as String).compareTo(b['name'] as String));
  operators.sort((a, b) => (a['name'] as String).compareTo(b['name'] as String));
  staticMethods.sort((a, b) => (a['name'] as String).compareTo(b['name'] as String));

  return <String, dynamic>{
    'constructors': constructors,
    'properties': properties,
    'methods': methods,
    'operators': operators,
    'staticMethods': staticMethods,
  };
}

void addSourceClasses(
  Map<String, ApiClass> classes,
  Directory root,
  String library,
) {
  if (!root.existsSync()) return;
  for (final entity in root.listSync(recursive: true, followLinks: false)) {
    if (entity is! File || !entity.path.endsWith('.dart')) continue;
    final sourceText = entity.readAsStringSync();
    final unit = parseUnit(sourceText, entity.path);
    final visitor = ClassVisitor();
    unit.accept(visitor);
    for (final declaration in visitor.classes) {
      final name = declaration.name.lexeme;
      if (name.startsWith('_')) continue;
      final sourcePath = entity.path.replaceAll('\\', '/');
      classes[name] = ApiClass(
        name: name,
        declaration: declaration,
        sourcePath: sourcePath,
        library: library,
        sourceText: sourceText,
      );
    }
  }
}

Set<String> exportedSourcePaths(File entrypoint) {
  final unit = parseUnit(entrypoint.readAsStringSync(), entrypoint.path);
  final exports = <String>{};
  for (final directive in unit.directives.whereType<ExportDirective>()) {
    final uri = directive.uri.stringValue;
    if (uri != null && uri.startsWith('src/')) {
      exports.add(uri.replaceAll('\\', '/'));
    }
  }
  return exports;
}

List<ApiClass> packageClasses(
  Directory packageRoot,
  String library,
  Map<String, ApiClass> allClasses,
) {
  final entrypoint = File('${packageRoot.path}/lib/$library.dart');
  final exports = exportedSourcePaths(entrypoint);
  final srcRoot = Directory('${packageRoot.path}/lib/src');
  final ownClasses = <ApiClass>[];
  for (final entity in srcRoot.listSync(recursive: true, followLinks: false)) {
    if (entity is! File || !entity.path.endsWith('.dart')) continue;
    final relative = entity.path
        .substring('${packageRoot.path}/lib/'.length)
        .replaceAll('\\', '/');
    if (!exports.contains(relative)) continue;
    final sourceText = entity.readAsStringSync();
    final unit = parseUnit(sourceText, entity.path);
    final visitor = ClassVisitor();
    unit.accept(visitor);
    for (final declaration in visitor.classes) {
      final name = declaration.name.lexeme;
      if (name.startsWith('_')) continue;
      final apiClass = ApiClass(
        name: name,
        declaration: declaration,
        sourcePath: relative,
        library: library,
        sourceText: sourceText,
      );
      allClasses[name] = apiClass;
      ownClasses.add(apiClass);
    }
  }
  return ownClasses;
}

bool isWidget(ApiClass apiClass, Map<String, ApiClass> allClasses) {
  final pending = <String>[
    if (apiClass.parentName != null) apiClass.parentName!,
    ...apiClass.mixinNames,
  ];
  final visited = <String>{};
  while (pending.isNotEmpty) {
    final name = pending.removeLast();
    if (name == 'Widget') return true;
    if (!visited.add(name)) continue;
    final ancestor = allClasses[name];
    if (ancestor == null) continue;
    if (ancestor.parentName != null) pending.add(ancestor.parentName!);
    pending.addAll(ancestor.mixinNames);
  }
  return false;
}

List<Map<String, dynamic>> inheritedMembers(
  ApiClass apiClass,
  Map<String, ApiClass> allClasses,
  Map<String, Map<String, dynamic>> memberCache,
) {
  final output = <Map<String, dynamic>>[];
  final pending = <String>[
    if (apiClass.parentName != null) apiClass.parentName!,
    ...apiClass.mixinNames.reversed,
  ];
  final visited = <String>{};
  final own = ownMembers(apiClass);
  final ownKeys = <String>{
    for (final property in own['properties'] as List<Map<String, dynamic>>)
      'property:${property['name']}',
    for (final method in own['methods'] as List<Map<String, dynamic>>)
      'method:${method['name']}',
    for (final operator in own['operators'] as List<Map<String, dynamic>>)
      'operator:${operator['name']}',
  };
  final added = <String>{};

  while (pending.isNotEmpty) {
    final name = pending.removeLast();
    if (!visited.add(name)) continue;
    final ancestor = allClasses[name];
    if (ancestor == null) continue;
    final members = memberCache.putIfAbsent(name, () => ownMembers(ancestor));
    for (final property in members['properties'] as List<Map<String, dynamic>>) {
      final key = 'property:${property['name']}';
      if (property['static'] == true || ownKeys.contains(key) || !added.add(key)) continue;
      output.add(<String, dynamic>{
        'kind': 'property',
        'name': property['name'],
        'type': property['type'],
        'declaredIn': name,
      });
    }
    for (final method in members['methods'] as List<Map<String, dynamic>>) {
      final key = 'method:${method['name']}';
      if (ownKeys.contains(key) || !added.add(key)) continue;
      output.add(<String, dynamic>{
        'kind': 'method',
        'name': method['name'],
        'signature': method['signature'],
        'declaredIn': name,
      });
    }
    for (final operator in members['operators'] as List<Map<String, dynamic>>) {
      final key = 'operator:${operator['name']}';
      if (ownKeys.contains(key) || !added.add(key)) continue;
      output.add(<String, dynamic>{
        'kind': 'operator',
        'name': operator['name'],
        'signature': operator['signature'],
        'declaredIn': name,
      });
    }
    if (ancestor.parentName != null) pending.add(ancestor.parentName!);
    pending.addAll(ancestor.mixinNames.reversed);
  }

  return output;
}

Map<String, dynamic> widgetData(
  ApiClass apiClass,
  Map<String, ApiClass> allClasses,
  Map<String, Map<String, dynamic>> memberCache,
  String package,
  String packageVersion,
) {
  final own = ownMembers(apiClass);
  final parent = apiClass.parentName;
  final documentationUrl =
      'https://pub.dev/documentation/$package/$packageVersion/$package/${apiClass.name}-class.html';
  return <String, dynamic>{
    'name': apiClass.name,
    'abstract': apiClass.declaration.abstractKeyword != null,
    'extends': parent,
    'mixins': apiClass.mixinNames,
    'description': cleanDoc(docSource(apiClass.declaration, apiClass.sourceText)),
    'source': apiClass.sourcePath,
    'documentationUrl': documentationUrl,
    ...own,
    'inheritedMembers':
        inheritedMembers(apiClass, allClasses, memberCache),
  };
}

Future<void> main(List<String> args) async {
  if (args.length != 5) {
    stderr.writeln(
        'Usage: generator <material-root> <material-version> <cupertino-root> <cupertino-version> <output-dir>');
    exitCode = 64;
    return;
  }

  final materialRoot = Directory(args[0]);
  final cupertinoRoot = Directory(args[2]);
  final outputRoot = Directory(args[4]);
  final allClasses = <String, ApiClass>{};
  final flutterLib = Directory(
      'C:/Users/md.shahidul/flutter/packages/flutter/lib/src');
  addSourceClasses(
      allClasses, Directory('${flutterLib.path}/widgets'), 'widgets');
  addSourceClasses(
      allClasses, Directory('${flutterLib.path}/foundation'), 'foundation');
  final materialClasses =
      packageClasses(materialRoot, 'material_ui', allClasses);
  final cupertinoClasses =
      packageClasses(cupertinoRoot, 'cupertino_ui', allClasses);
  final memberCache = <String, Map<String, dynamic>>{};

  for (final entry in <(String, Directory, String, List<ApiClass>)>[
    ('material', materialRoot, args[1], materialClasses),
    ('cupertino', cupertinoRoot, args[3], cupertinoClasses),
  ]) {
    final library = entry.$1;
    final package = entry.$2;
    final version = entry.$3;
    final candidates = entry.$4;
    final packageName = library == 'material' ? 'material_ui' : 'cupertino_ui';
    final widgets = candidates
        .where((apiClass) => isWidget(apiClass, allClasses))
        .toList()
      ..sort((a, b) => a.name.compareTo(b.name));
    final pubspec = File('${package.path}/pubspec.yaml').readAsLinesSync();
    final flutterConstraint = pubspec
        .firstWhere((line) => line.trimLeft().startsWith('flutter:'))
        .split(':')
        .skip(1)
        .join(':')
        .trim();
    final payload = <String, dynamic>{
      'schemaVersion': '1.0.0',
      'library': library,
      'package': packageName,
      'packageVersion': version,
      'import': 'package:$packageName/$packageName.dart',
      'flutterConstraint': flutterConstraint,
      'source': 'https://pub.dev/packages/$packageName',
      'documentation': 'https://docs.flutter.dev/ui/widgets/$library',
      'widgetCount': widgets.length,
      'widgets': widgets
          .map((apiClass) => widgetData(
                apiClass,
                allClasses,
                memberCache,
                packageName,
                version,
              ))
          .toList(),
    };
    final file = File(
        '${outputRoot.path}/flutter_${library}_widgets_api.json');
    await file.writeAsString(
      const JsonEncoder.withIndent('  ').convert(payload) + '\n',
    );
    stdout.writeln('${file.path}: ${widgets.length} widget classes');
  }
}
