const TUTORIAL_STATE_KEY = 'lumex.tutorial.state.v1';
let activeLesson = null;
let selectedLessonId = null;
let playgroundSource = '';
let lessonPreviousFocus = null;

function lessonDom(id) {
    return document.getElementById(id);
}

function setLessonText(id, value) {
    const el = lessonDom(id);
    if (el) el.textContent = String(value ?? '');
}

function setLessonHtml(id, value) {
    const el = lessonDom(id);
    if (el) el.innerHTML = value;
}

function escapeLessonAttr(value) {
    return escapeHtml(String(value ?? '')).replace(/"/g, '&quot;').replace(/'/g, '&#39;');
}

function lessonLevelName(level) {
    return (LEVELS.find(l => l.level === level) || LEVELS[0] || { name: 'Lesson' }).name;
}

function lessonLineCount(code) {
    return String(code ?? '').split('\n').length;
}

function updateLessonLineCount(code) {
    const count = lessonLineCount(code);
    setLessonText('lessonLineCount', `${count} lines`);
    return count;
}

function readTutorialState() {
    try { return JSON.parse(localStorage.getItem(TUTORIAL_STATE_KEY) || '{}') || {}; } catch { return {}; }
}

function saveTutorialState(patch) {
    try { localStorage.setItem(TUTORIAL_STATE_KEY, JSON.stringify({ ...readTutorialState(), ...patch })); } catch { }
}

function localizedLesson(lesson, field) {
    const lang = currentLang || 'en';
    return (lesson?.[field] && (lesson[field][lang] || lesson[field].en)) || '';
}

function renderLevelFilters() {
    const dock = lessonDom('levelFilters');
    const nav = lessonDom('lessonLevelNav');
    const entries = [{ level: 0, name: 'All' }].concat(LEVELS.map(l => ({ level: l.level, name: String(l.level) })));
    if (dock) dock.innerHTML = entries.map(entry => `<button type="button" onclick="setLevelFilter(${entry.level}, { alignLesson: false })" id="levelBtn${entry.level}" class="px-2 py-1 rounded border ${levelFilter === entry.level ? 'border-indigo-500 bg-indigo-600 text-white' : 'border-slate-700 bg-slate-900 text-slate-300'}">${escapeHtml(String(entry.name))}</button>`).join('');
    if (nav) nav.innerHTML = entries.map(entry => `<button type="button" id="lessonNavBtn${entry.level}" onclick="setLevelFilter(${entry.level}, { alignLesson: true })" class="${levelFilter === entry.level ? 'active' : ''}">${escapeHtml(String(entry.name))}</button>`).join('');
}

function setLevelFilter(level, options = {}) {
    const settings = typeof options === 'boolean' ? { alignLesson: options } : options;
    levelFilter = Number(level) || 0;
    saveTutorialState({ levelFilter });
    renderLevelFilters();
    const selected = fullTutorials.find(t => t.id === selectedLessonId) || activeLesson;
    const firstInLevel = levelFilter && (!selected || selected.level !== levelFilter)
        ? fullTutorials.find(t => t.level === levelFilter) : null;
    if (firstInLevel) {
        selectedLessonId = firstInLevel.id;
        saveTutorialState({ lastLessonId: firstInLevel.id });
        if (settings.alignLesson === true && activeLesson && activeLesson.level !== levelFilter) {
            loadTutorial(firstInLevel.id, { keepDrawer: true });
            return;
        }
    }
    renderTutorials();
}

function tutorialCardMarkup(lesson, done, compact) {
    const complete = done.includes(lesson.id);
    const base = compact ? 'lesson-nav-card' : 'tutorial-card';
    const active = lesson.id === selectedLessonId ? 'active' : '';
    const lessonId = escapeLessonAttr(lesson.id);
    const badge = `<span class="flex-none w-5 h-5 rounded-full text-[9px] flex items-center justify-center ${complete ? 'bg-emerald-600 text-white' : 'bg-slate-800 text-slate-400'}">${complete ? '✓' : escapeHtml(String(lesson.step ?? ''))}</span>`;
    const title = escapeHtml(String(localizedLesson(lesson, 'titles') || lesson.id || 'Lesson'));
    const summary = escapeHtml(String(localizedLesson(lesson, 'summaries') || ''));
    const icon = escapeLessonAttr(lesson.icon || 'fa-circle');
    const prereq = lesson.prereq ? `← ${escapeHtml(String(localizedLesson(lesson.prereq, 'titles') || 'previous lesson'))}` : '← start here';
    const score = lessonScore(lesson);
    const max = lessonMaxScore(lesson);
    const passed = (lesson.steps || []).filter((_, index) => lessonLearning(lesson.id).steps?.[index]?.quiz?.passed).length;
    const progress = max ? Math.round(score / max * 100) : 0;
    const scoreLine = `<div class="mt-1 flex items-center gap-2 text-[9px] text-indigo-300"><span class="font-bold">${score}/${max} pts</span><span class="flex-1 h-1 rounded-full bg-slate-800 overflow-hidden"><span class="block h-full bg-emerald-500" style="width:${progress}%"></span></span><span>${passed}/${lesson.steps?.length || 0} ✓</span></div>`;
    if (compact) {
        return `<div class="${base} ${active}" data-lesson-id="${lessonId}" onclick="loadTutorial('${lessonId}')">
            <div class="flex items-center gap-2">${badge}<span class="font-bold text-[10px] text-indigo-200 truncate">${title}</span></div>
            <div class="mt-1 text-[9px] leading-snug text-slate-500 truncate">${summary}</div>
            ${scoreLine}
        </div>`;
    }
    return `<div class="${base} ${active}" data-lesson-id="${lessonId}" onclick="loadTutorial('${lessonId}')">
        <div class="flex items-center gap-2">
            ${badge}
            <i class="fa-solid ${icon} text-indigo-400"></i>
            <span class="font-bold text-indigo-200">${title}</span>
        </div>
        <div class="text-slate-400 text-[10px] mt-1 leading-relaxed">${summary}</div>
        ${scoreLine}
        <div class="text-[9px] text-slate-600 mt-1">${prereq}</div>
    </div>`;
}

function renderTutorials() {
    const modal = lessonDom('lessonModal');
    const modalOpen = modal ? modal.classList.contains('open') : false;
    const dockSearch = lessonDom('tutorialSearch');
    const navSearch = lessonDom('lessonNavSearch');
    if (modalOpen && dockSearch && navSearch) dockSearch.value = navSearch.value;
    if (!modalOpen && dockSearch && navSearch) navSearch.value = dockSearch.value;
    const query = String((modalOpen ? navSearch : dockSearch)?.value || '').toLowerCase();
    saveTutorialState({ query });
    const done = completedLessons() || [];
    const total = fullTutorials.length;
    const progress = total ? Math.round(done.length / total * 100) : 0;
    setLessonText('tutorialProgressText', `${done.length} / ${total}`);
    setLessonText('lessonAppProgress', `${done.length} / ${total}`);
    const dockBar = lessonDom('tutorialProgressBar');
    const appBar = lessonDom('lessonAppProgressBar');
    if (dockBar) dockBar.style.width = `${progress}%`;
    if (appBar) appBar.style.width = `${progress}%`;
    const lessons = fullTutorials.filter(t => {
        if (levelFilter && t.level !== levelFilter) return false;
        const hay = `${t.step} ${t.id} ${localizedLesson(t, 'titles')} ${localizedLesson(t, 'summaries')}`.toLowerCase();
        return hay.includes(query);
    });
    setLessonText('tutorialCount', `${lessons.length} shown · ${total} lessons · ${String(currentLang || 'en').toUpperCase()}`);
    setLessonText('lessonNavCount', `${lessons.length} / ${total}`);
    updateScoreUI();
    let dockHtml = '';
    let navHtml = '';
    LEVELS.forEach(lvl => {
        const group = lessons.filter(t => t.level === lvl.level);
        if (!group.length) return;
        const groupDone = group.filter(t => done.includes(t.id)).length;
        const groupScore = group.reduce((sum, item) => sum + lessonScore(item), 0);
        dockHtml += `<div class="flex items-center gap-2 pt-2 pb-1 px-1 border-t border-slate-800 first:border-t-0">
            <i class="fa-solid ${escapeLessonAttr(lvl.icon)} ${escapeLessonAttr(lvl.accent)}"></i>
            <span class="font-bold ${escapeLessonAttr(lvl.accent)}">${escapeHtml(String(lvl.name))}</span>
            <span class="ml-auto text-[9px] text-slate-500">${groupDone}/${group.length} · ${groupScore} pts</span>
        </div>`;
        navHtml += `<div class="lesson-nav-group">${escapeHtml(String(lvl.name))} · ${groupDone}/${group.length} · ${groupScore} pts</div>`;
        group.forEach(t => {
            dockHtml += tutorialCardMarkup(t, done, false);
            navHtml += tutorialCardMarkup(t, done, true);
        });
    });
    setLessonHtml('tutorialListContainer', dockHtml || '<div class="text-[10px] text-slate-500 px-1">No lessons match this filter.</div>');
    setLessonHtml('lessonNavList', navHtml || '<div class="text-[10px] text-slate-500 px-1">No lessons match this filter.</div>');
}
