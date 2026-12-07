let lessonReferenceText = '';

function renderLessonReference(text) {
    lessonReferenceText = String(text ?? '');
    const lines = lessonReferenceText.split(/\r?\n/);
    const query = String(lessonDom('lessonReferenceFilter')?.value || '').trim().toLowerCase();
    const matches = query ? lines.filter(line => line.toLowerCase().includes(query)) : lines;
    setLessonText('lessonModalReference', matches.join('\n'));
    setLessonText('lessonReferenceCount', `${matches.length} / ${lines.length} lines`);
}

function filterLessonReference() {
    renderLessonReference(lessonReferenceText);
}

function loadLessonReference(lesson) {
    const filter = lessonDom('lessonReferenceFilter');
    if (filter) filter.value = '';
    if (!lesson) return renderLessonReference('Reference unavailable.');
    if (lesson.referenceEndpoint) {
        renderLessonReference('Loading complete SDK symbol catalog…');
        fetch(lesson.referenceEndpoint).then(response => response.ok ? response.json() : null).then(payload => {
            if (!activeLesson || activeLesson.id !== lesson.id) return;
            if (!payload || !Array.isArray(payload.symbols)) return renderLessonReference(lesson.reference || 'Reference unavailable.');
            const lines = ['All 1,200 Lumex SDK standard symbols', '====================================', 'Name                            Signature                                         Purpose', ''];
            payload.symbols.forEach(symbol => lines.push(`${padReferenceLabel(symbol.name, 32)}${padReferenceLabel(symbol.signature, 52)}${symbol.purpose || ''}`.trimEnd()));
            renderLessonReference(lines.join('\n'));
        }).catch(() => {
            if (activeLesson && activeLesson.id === lesson.id) renderLessonReference(lesson.reference || 'Reference unavailable.');
        });
        return;
    }
    renderLessonReference(lesson.reference || 'No extra reference for this lesson.');
}
