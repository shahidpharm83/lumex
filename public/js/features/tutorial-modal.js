function toggleLessonSidebar(force) {
    const sidebar = lessonDom('lessonSidebar');
    const button = lessonDom('lessonSidebarToggle');
    const backdrop = lessonDom('lessonDrawerBackdrop');
    if (!sidebar || !button) return;
    const open = typeof force === 'boolean' ? force : !sidebar.classList.contains('open');
    sidebar.classList.toggle('open', open);
    backdrop?.classList.toggle('open', open);
    button.setAttribute('aria-expanded', String(open));
    if (open) lessonDom('lessonNavSearch')?.focus();
}

async function copyLessonCode() {
    const code = playgroundCode();
    try {
        if (navigator.clipboard?.writeText) {
            await navigator.clipboard.writeText(code);
        } else {
            const textarea = document.createElement('textarea');
            textarea.value = code;
            textarea.style.position = 'fixed';
            textarea.style.opacity = '0';
            document.body.appendChild(textarea);
            textarea.select();
            document.execCommand('copy');
            textarea.remove();
        }
        setPlaygroundStatus('Playground code copied');
    } catch {
        setPlaygroundStatus('Copy failed');
    }
}

function isLessonTypingTarget(target) {
    return Boolean(target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT' || target.isContentEditable));
}

function handleLessonKeydown(event) {
    const modal = lessonDom('lessonModal');
    if (!modal || !modal.classList.contains('open')) return;
    const key = String(event.key || '');
    const mod = event.ctrlKey || event.metaKey;
    if (key === 'Escape') {
        event.preventDefault();
        if (lessonDom('lessonSidebar')?.classList.contains('open')) toggleLessonSidebar(false);
        else closeLessonModal();
        return;
    }
    if (mod && event.shiftKey && key.toLowerCase() === 'c') {
        event.preventDefault();
        void copyLessonCode();
        return;
    }
    if (mod && key === 'Enter') {
        event.preventDefault();
        if (activeWorkbenchTab === 'code') runPlayground();
        else void compilePlayground();
        return;
    }
    if (mod && key.toLowerCase() === 'k') {
        event.preventDefault();
        toggleLessonSidebar(true);
        lessonDom('lessonNavSearch')?.focus();
        return;
    }
    if (key === 'Tab') {
        const focusables = [...modal.querySelectorAll('button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])')]
            .filter(el => el.offsetParent !== null || el === document.activeElement);
        if (!focusables.length) return;
        const first = focusables[0];
        const last = focusables[focusables.length - 1];
        if (event.shiftKey && document.activeElement === first) {
            event.preventDefault();
            last.focus();
        } else if (!event.shiftKey && document.activeElement === last) {
            event.preventDefault();
            first.focus();
        }
        return;
    }
    if (mod || event.altKey || isLessonTypingTarget(event.target)) return;
    if (key === 'ArrowLeft') {
        event.preventDefault();
        openPreviousLesson();
    } else if (key === 'ArrowRight') {
        event.preventDefault();
        openNextLesson();
    }
}

function restoreTutorialState() {
    const state = readTutorialState();
    if (state.lastLessonId && fullTutorials.some(t => t.id === state.lastLessonId)) selectedLessonId = state.lastLessonId;
    if (state.levelFilter !== undefined && Number.isFinite(Number(state.levelFilter))) setLevelFilter(Number(state.levelFilter), { alignLesson: false });
    const query = typeof state.query === 'string' ? state.query : '';
    const navSearch = lessonDom('lessonNavSearch');
    const dockSearch = lessonDom('tutorialSearch');
    if (navSearch) navSearch.value = query;
    if (dockSearch) dockSearch.value = query;
    if (typeof state.workbenchTab === 'string') switchWorkbenchTab(state.workbenchTab);
    renderLevelFilters();
    renderTutorials();
}

function loadTutorial(lessonId, options = {}) {
    const keepDrawer = typeof options === 'boolean' ? options : Boolean(options.keepDrawer);
    const lesson = fullTutorials.find(t => t.id === lessonId) || fullTutorials[0];
    if (!lesson) {
        setPlaygroundStatus('No lessons available');
        return;
    }
    const modal = lessonDom('lessonModal');
    if (modal && !modal.classList.contains('open')) lessonPreviousFocus = document.activeElement;
    activeLesson = lesson;
    selectedLessonId = lesson.id;
    saveTutorialState({ lastLessonId: lesson.id });
    loadLessonReference(lesson);
    const annotated = annotateCode(lesson.code);
    const editor = lessonDom('codeEditor');
    if (editor) editor.value = annotated;
    const fileName = lessonDom('activeFileName');
    if (fileName) fileName.textContent = `tutorials/${lesson.id}.lumex`;
    try {
        renderLessonEmulatorPreview(annotated, lesson);
    } catch (error) {
        logToConsole(`[Tutorial Preview] ${error.message}`);
    }
    const lvl = LEVELS.find(l => l.level === lesson.level) || LEVELS[0] || { name: 'Lesson' };
    const locale = String(currentLang || 'en');
    const steps = Array.isArray(lesson.steps) ? lesson.steps : [];
    const count = lessonLineCount(annotated);
    setLessonText('lessonModalTitle', localizedLesson(lesson, 'titles') || lesson.id);
    setLessonText('lessonModalMeta', `Lesson ${lesson.step}/${fullTutorials.length} · ${lvl.name} · ${steps.length} steps`);
    setLessonText('lessonHeroSummary', localizedLesson(lesson, 'summaries'));
    setLessonHtml('lessonHeroChips', `<span class="lesson-chip">${escapeHtml(String(lvl.name))}</span>
        <span class="lesson-chip">${steps.length} steps</span>
        <span class="lesson-chip">${isCompleted(lesson.id) ? 'Completed' : 'In progress'}</span>
        <span class="lesson-chip">${escapeHtml(locale.toUpperCase())}</span>`);
    renderLumexPrimer(lesson);
    guidedStepIndex = 0;
    openLearnStepKey = steps.length ? quizKey(lesson.id, 0) : null;
    openQuizKey = null;
    quizFeedback = {};
    renderLessonSteps(lesson);
    const playground = lessonDom('lessonPlayground');
    if (playground) playground.value = annotated;
    playgroundSource = annotated;
    setPlaygroundStatus(`${count} lines · editable · learn each step then take its check`);
    updateLessonLineCount(annotated);
    updateScoreUI();
    resetWidgetSource();
    if (modal) modal.classList.add('open');
    alignLabToStep(0);
    if (!keepDrawer) toggleLessonSidebar(false);
    logToConsole(`[Tutorial Hub ${locale}] ${localizedLesson(lesson, 'titles')} loaded with deep dive and editable playground (${count} lines).`);
    renderTutorials();
    const activeNav = document.querySelector(`#lessonNavList [data-lesson-id="${escapeLessonAttr(lesson.id)}"]`);
    if (activeNav?.scrollIntoView) activeNav.scrollIntoView({ block: 'nearest' });
    lessonDom('lessonModalClose')?.focus();
}

function closeLessonModal() {
    const modal = lessonDom('lessonModal');
    if (!modal) return;
    modal.classList.remove('open');
    toggleLessonSidebar(false);
    const target = lessonPreviousFocus && document.contains(lessonPreviousFocus) ? lessonPreviousFocus : lessonDom('tabTutorialsBtn');
    if (target?.focus) target.focus();
    lessonPreviousFocus = null;
}

function markActiveComplete() {
    if (!activeLesson) return;
    if (!lessonQuizPassed(activeLesson)) {
        const index = (activeLesson.steps || []).findIndex((_, i) => !lessonLearning(activeLesson.id).steps?.[i]?.quiz?.passed);
        if (index >= 0) {
            openLearnStepKey = quizKey(activeLesson.id, index);
            openQuizKey = openLearnStepKey;
            renderLessonSteps(activeLesson);
            document.querySelector(`[data-learn-step="${index}"]`)?.scrollIntoView({ block: 'center', behavior: 'smooth' });
        }
        setPlaygroundStatus(`Finish the quick check for step ${index + 1} first`);
        logToConsole(`[Tutorial Hub] Complete every step check before finishing ${activeLesson.id}.`);
        return;
    }
    const data = lessonLearning(activeLesson.id);
    if (!data.bonus) patchLessonLearning(activeLesson.id, { bonus: 1, completedAt: new Date().toISOString() });
    markLessonComplete(activeLesson.id);
    const chips = document.querySelectorAll('#lessonHeroChips .lesson-chip');
    if (chips[2]) chips[2].textContent = 'Completed';
    updateScoreUI();
    renderTutorials();
    setPlaygroundStatus(`Lesson complete · +${COMPLETE_BONUS} bonus points`);
    logToConsole(`[Tutorial Hub] ${activeLesson.id} scored ${lessonScore(activeLesson)}/${lessonMaxScore(activeLesson)} points.`);
}

function openNextLesson() {
    if (!activeLesson) return;
    const index = fullTutorials.findIndex(t => t.id === activeLesson.id);
    const next = fullTutorials[index + 1];
    if (next) loadTutorial(next.id);
    else logToConsole('[Tutorial Hub] You reached the final mastery lesson.');
}

function openPreviousLesson() {
    if (!activeLesson) return;
    const index = fullTutorials.findIndex(t => t.id === activeLesson.id);
    const previous = fullTutorials[index - 1];
    if (previous) loadTutorial(previous.id);
    else logToConsole('[Tutorial Hub] You are at the first lesson.');
}

function insertLesson() {
    if (!activeLesson) return;
    const code = annotateCode(activeLesson.code);
    const editor = lessonDom('codeEditor');
    if (editor) editor.value = code;
    try {
        renderLessonEmulatorPreview(code, activeLesson);
    } catch (error) {
        logToConsole(`[Tutorial Preview] ${error.message}`);
    }
    closeLessonModal();
    logToConsole(`[Tutorial Hub] Inserted commented ${activeLesson.id}.lumex into editor.`);
}
