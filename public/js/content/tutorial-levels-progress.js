const LEVELS = LUMEX_CURRICULUM.map(section => ({ level: section.n, name: `${section.n}. ${section.name}`, icon: section.icon, accent: section.accent }));

function legacySection(id) {
    if (/compiler|lsp/i.test(id)) return 12;
    if (/color|icon|ui|adaptive/i.test(id)) return 11;
    if (/platform|security|state_management/i.test(id)) return 9;
    if (/backend|concurrency|ai|core_functions/i.test(id)) return 10;
    if (/collections|data_type|variables|files|errors|functions_mastery/i.test(id)) return 2;
    return 1;
}

const PATH_META = {};
const PATH_ORDER = [];
introTutorials.forEach(t => { PATH_META[t.id] = 1; PATH_ORDER.push(t.id); });
curriculumLessons.forEach(t => { PATH_META[t.id] = t.section; PATH_ORDER.push(t.id); });
fullTutorials.filter(t => !PATH_ORDER.includes(t.id)).forEach(t => {
    PATH_META[t.id] = legacySection(t.id);
    PATH_ORDER.push(t.id);
});

const PROGRESS_KEY = 'lumexTutorialProgress';
let levelFilter = 0;

function completedLessons() {
    try { return JSON.parse(localStorage.getItem(PROGRESS_KEY) || '[]'); } catch (e) { return []; }
}
function isCompleted(id) { return completedLessons().includes(id); }
function markLessonComplete(id) {
    const done = completedLessons();
    if (!done.includes(id)) done.push(id);
    localStorage.setItem(PROGRESS_KEY, JSON.stringify(done));
    renderTutorials();
    logToConsole(`[Tutorial Hub] Completed ${id} · ${done.length}/${fullTutorials.length} lessons done.`);
}

fullTutorials.forEach(t => {
    t.level = PATH_META[t.id] || 2;
    t.order = PATH_ORDER.indexOf(t.id) + 1;
    t.prereq = t.order > 1 ? fullTutorials.find(x => x.order === t.order - 1) : null;
});
fullTutorials.forEach(t => { if (t.prereq) t.prereq = fullTutorials.find(x => x.order === t.order - 1); });
fullTutorials.sort((a, b) => a.order - b.order);
fullTutorials.forEach((t, i) => { t.step = i + 1; });
