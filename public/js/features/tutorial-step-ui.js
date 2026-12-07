function isGuidedStepComplete(lesson, index) {
    const data = lessonLearning(lesson.id).steps?.[index] || {};
    return Boolean(data.learned && data.quiz?.passed);
}

function canEnterGuidedStep(lesson, index) {
    for (let i = 0; i < index; i += 1) {
        if (!lessonLearning(lesson.id).steps?.[i]?.learned) return false;
    }
    return true;
}

function renderStepContext(lesson, index) {
    setLessonHtml('lessonModalGuide', lessonGuide(lesson, index));
    setLessonHtml('lessonDeepDive', deepDive(lesson, index));
}

function goToLessonStep(index) {
    if (!activeLesson) return;
    const steps = activeLesson.steps || [];
    const number = Math.max(0, Math.min(steps.length - 1, Number(index) || 0));
    if (!canEnterGuidedStep(activeLesson, number)) {
        setPlaygroundStatus(`Step ${number + 1} is locked · finish the previous steps first`);
        return;
    }
    const key = quizKey(activeLesson.id, number);
    if (openLearnStepKey !== key) openQuizKey = isGuidedStepComplete(activeLesson, number) ? key : null;
    openLearnStepKey = key;
    guidedStepIndex = number;
    alignLabToStep(number);
    renderLessonSteps(activeLesson);
    document.querySelector(`[data-learn-step="${number}"]`)?.scrollIntoView({ block: 'nearest' });
    setPlaygroundStatus(`Step ${number + 1} of ${steps.length} · ${labForStep(activeLesson, number).topic} aligned`);
}

function nextGuidedStep() {
    if (!activeLesson) return;
    const steps = activeLesson.steps || [];
    const learned = Boolean(lessonLearning(activeLesson.id).steps?.[guidedStepIndex]?.learned);
    if (!learned) {
        setPlaygroundStatus(`Step ${guidedStepIndex + 1} needs “I understand” before continuing`);
        const feedback = document.querySelector(`[data-learn-step="${guidedStepIndex}"] .learn-nav-feedback`);
        if (feedback) {
            feedback.textContent = `Mark “I understand” to unlock step ${Math.min(guidedStepIndex + 2, steps.length)}.`;
            feedback.classList.add('show');
            feedback.scrollIntoView({ block: 'nearest' });
        }
        return;
    }
    if (guidedStepIndex < steps.length - 1) goToLessonStep(guidedStepIndex + 1);
    else markActiveComplete();
}

function renderLessonSteps(lesson) {
    if (!lesson) return;
    const data = lessonLearning(lesson.id);
    const steps = Array.isArray(lesson.steps) ? lesson.steps : [];
    const current = Math.max(0, Math.min(steps.length - 1, Number(guidedStepIndex) || 0));
    guidedStepIndex = current;
    const progressHtml = steps.map((step, index) => {
        const complete = isGuidedStepComplete(lesson, index);
        const locked = !canEnterGuidedStep(lesson, index);
        const classes = [complete ? 'done' : '', index === current ? 'current' : '', locked ? 'locked' : ''].filter(Boolean).join(' ');
        return `<button type="button" class="${classes}" onclick="goToLessonStep(${index})" ${locked ? 'disabled' : ''} title="${escapeHtml(step)}">${complete ? '✓' : index + 1}</button>`;
    }).join('');
    setLessonHtml('lessonStepProgress', progressHtml || '<span class="text-[10px] text-slate-500">No steps are defined for this lesson.</span>');
    const html = steps.map((step, index) => {
        const key = quizKey(lesson.id, index);
        const stepData = data.steps?.[index] || {};
        const guide = stepExplanation(lesson, step, index);
        const quiz = stepQuiz(lesson, step, index);
        const termHtml = (guide.terms || []).map(([term, meaning]) => `<div class="learn-term"><strong>${escapeHtml(term)}</strong>${escapeHtml(meaning)}</div>`).join('');
        const codeItemHtml = (items, cardClass, numClass, codeClass) => (items || []).map((item, itemIndex) => `<div class="${cardClass}"><span class="${numClass}">${itemIndex + 1}</span><div class="${cardClass}-copy"><div>${escapeHtml(item.text)}</div><pre class="${codeClass}">${escapeHtml(item.code)}</pre></div></div>`).join('');
        const examplesHtml = codeItemHtml(guide.examples, 'learn-example', 'learn-example-num', 'learn-example-code');
        const useCasesHtml = codeItemHtml(guide.useCases, 'learn-usecase', 'learn-usecase-num', 'learn-usecase-code');
        const walkHtml = (guide.walkthrough || []).map(item => `<div class="learn-line"><div class="learn-line-code"><span>${item.number}</span>${escapeHtml(item.line)}</div><div class="learn-line-note">${escapeHtml(item.note)}</div></div>`).join('');
        const listHtml = items => (items || []).map(item => `<li>${escapeHtml(item)}</li>`).join('');
        const referenceHtml = guide.reference ? `<div class="learn-reference"><div class="learn-section-label">Reference excerpt</div><pre class="learn-code-snippet">${escapeHtml(guide.reference)}</pre></div>` : '';
        const howHtml = (guide.howToApply || []).map((item, itemIndex) => `<li><strong>${itemIndex + 1}. ${escapeHtml(item.action)}</strong><span>${escapeHtml(item.check)}</span></li>`).join('');
        const applicationsHtml = (guide.applications || []).map(item => `<div class="learn-application">
            <div class="learn-application-title">${escapeHtml(item.title)}</div>
            <div class="learn-application-row"><strong>Where</strong><span>${escapeHtml(item.where)}</span></div>
            <div class="learn-application-row"><strong>How</strong><pre class="learn-application-code">${escapeHtml(item.code)}</pre></div>
            <div class="learn-application-row"><strong>Why</strong><span>${escapeHtml(item.why)}</span></div>
            <div class="learn-application-row"><strong>Try</strong><span>${escapeHtml(item.try)}</span></div>
            <div class="learn-application-row"><strong>Watch</strong><span>${escapeHtml(item.watch)}</span></div>
            <div class="learn-application-row"><strong>See</strong><span>${escapeHtml(item.observe)}</span></div>
        </div>`).join('');
        const open = index === current;
        const quizOpen = openQuizKey === key;
        const feedback = quizFeedback[key];
        const learned = Boolean(stepData.learned);
        const passed = Boolean(stepData.quiz?.passed);
        const complete = isGuidedStepComplete(lesson, index);
        const points = (learned ? LEARN_POINTS : 0) + (passed ? (stepData.quiz.points || QUIZ_POINTS) : 0);
        const feedbackHtml = feedback ? `<div class="quiz-feedback ${feedback.type === 'good' ? 'good' : 'try'}">${escapeHtml(feedback.text)}</div>` : '';
        const quizHtml = quizOpen ? `<div class="quiz-panel open">
            <div class="quiz-question">${escapeHtml(quiz.question)}</div>
            <div class="quiz-options">${quiz.options.map((option, optionIndex) => {
                let stateClass = '';
                if (passed && optionIndex === quiz.answer) stateClass = 'correct';
                else if (feedback?.type === 'try' && optionIndex === feedback.chosen) stateClass = 'wrong';
                return `<button type="button" class="quiz-option ${stateClass}" ${passed ? 'disabled' : ''} onclick="answerStepQuiz(${index},${optionIndex})"><span class="text-indigo-400 font-bold">${String.fromCharCode(65 + optionIndex)}.</span><span>${escapeHtml(option)}</span></button>`;
            }).join('')}</div>
            ${feedbackHtml}
            ${stepData.quiz?.revealed && !passed ? `<div class="learn-action-row"><button type="button" onclick="reviewStepQuiz(${index})">Mark reviewed (+2)</button></div>` : ''}
        </div>` : '';
        const nextLabel = index === steps.length - 1 ? 'Finish lesson' : 'Next step';
        const canContinue = learned;
        const navHtml = `<div class="learn-guide-nav">
            <button type="button" onclick="goToLessonStep(${index - 1})" ${index === 0 ? 'disabled' : ''}><i class="fa-solid fa-arrow-left mr-1"></i>Back</button>
            <span class="learn-guide-count">Step ${index + 1} of ${steps.length} · ${canContinue ? 'ready to continue' : 'mark “I understand” to continue'}</span>
            <button type="button" class="guide-next ${canContinue ? 'ready' : 'locked'}" title="${canContinue ? 'Continue to the next step' : 'Mark “I understand” to continue'}" onclick="nextGuidedStep()">${nextLabel}<i class="fa-solid fa-arrow-right ml-1"></i></button>
        </div>`;
        return `<div class="learn-step ${learned && passed ? 'learned' : ''} ${open ? 'open' : ''}" data-learn-step="${index}">
            <div class="learn-step-head" onclick="goToLessonStep(${index})">
                <span class="learn-step-num">${learned && passed ? '✓' : index + 1}</span>
                <span class="learn-step-title">${escapeHtml(step)}</span>
                <span class="learn-step-points">${points}/${LEARN_POINTS + QUIZ_POINTS}</span>
                <i class="fa-solid fa-chevron-right learn-step-chevron"></i>
            </div>
            <div class="learn-step-body">
                <div class="learn-intro">
                    <div class="learn-section-label">${escapeHtml(guide.title)}</div>
                    <div class="learn-text">${escapeHtml(guide.overview)}</div>
                </div>
                <section class="learn-panel learn-apply-panel">
                    <div class="learn-section-label">Where and how to apply this</div>
                    <div class="learn-apply-lead">${escapeHtml(guide.applicationLead || guide.overview)}</div>
                    <ol class="learn-apply-steps">${howHtml}</ol>
                </section>
                <div class="learn-grid learn-grid-applications">
                    ${applicationsHtml}
                </div>
                <div class="learn-grid learn-grid-code">
                    <section class="learn-panel">
                        <div class="learn-section-label">Line-by-line walkthrough</div>
                        <div class="learn-walk">${walkHtml}</div>
                    </section>
                    <section class="learn-panel">
                        <div class="learn-section-label">Key ideas</div>
                        <div class="learn-terms">${termHtml}</div>
                    </section>
                </div>
                <div class="learn-grid learn-grid-examples">
                    <section class="learn-panel">
                        <div class="learn-section-label">Five everyday examples with code</div>
                        <div class="learn-examples">${examplesHtml}</div>
                    </section>
                    <section class="learn-panel">
                        <div class="learn-section-label">Five real-world use cases with code</div>
                        <div class="learn-usecases">${useCasesHtml}</div>
                    </section>
                </div>
                <div class="learn-grid learn-grid-practice">
                    <section class="learn-panel">
                        <div class="learn-section-label">Follow the data</div>
                        <ol class="learn-flow">${listHtml(guide.flow)}</ol>
                        <div class="learn-section-label">Common mistakes</div>
                        <ul class="learn-pitfalls">${listHtml(guide.pitfalls)}</ul>
                    </section>
                    <section class="learn-panel">
                        <div class="learn-section-label">Try it yourself</div>
                        <ul class="learn-try">${listHtml(guide.tryIt)}</ul>
                        <div class="learn-section-label">Expected result</div>
                        <div class="learn-expected">${escapeHtml(guide.expected)}</div>
                    </section>
                </div>
                ${referenceHtml}
                <div class="learn-action-row">
                    <button type="button" class="${learned ? 'learn-learned-btn' : ''}" onclick="markStepLearned(${index})">${learned ? 'Learned · +5' : 'I understand · +5'}</button>
                    <button type="button" class="learn-check-btn" onclick="openStepQuiz(${index})">${passed ? 'Check passed · review' : 'Quick check · +10'}</button>
                    <button type="button" onclick="insertStepCode(${index})">Put code in playground</button>
                    <button type="button" onclick="alignLabToStep(${index}); openFocusedLab()">Open matched lab</button>
                </div>
                ${quizHtml}
                ${navHtml}
                <div class="learn-nav-feedback" role="status"></div>
            </div>
        </div>`;
    }).join('');
    setLessonHtml('lessonModalSteps', html || '<div class="text-[10px] text-slate-500">No steps are defined for this lesson.</div>');
    renderStepContext(lesson, current);
}

function toggleLearnStep(index) {
    goToLessonStep(index);
}

function markStepLearned(index) {
    if (!activeLesson) return;
    guidedStepIndex = Math.max(0, Math.min(activeLesson.steps.length - 1, Number(index) || 0));
    patchStepLearning(activeLesson.id, index, { learned: true });
    renderLessonSteps(activeLesson);
    updateScoreUI();
    renderTutorials();
    setPlaygroundStatus(`Step ${index + 1} marked as learned · +${LEARN_POINTS} pts`);
}

function openStepQuiz(index) {
    if (!activeLesson) return;
    guidedStepIndex = Math.max(0, Math.min(activeLesson.steps.length - 1, Number(index) || 0));
    const key = quizKey(activeLesson.id, index);
    openLearnStepKey = key;
    openQuizKey = openQuizKey === key && !quizFeedback[key] ? null : key;
    alignLabToStep(index);
    renderLessonSteps(activeLesson);
}

function answerStepQuiz(index, optionIndex) {
    if (!activeLesson) return;
    guidedStepIndex = Math.max(0, Math.min(activeLesson.steps.length - 1, Number(index) || 0));
    const key = quizKey(activeLesson.id, index);
    const current = lessonLearning(activeLesson.id).steps?.[index] || {};
    if (current.quiz?.passed) return;
    const quiz = stepQuiz(activeLesson, activeLesson.steps[index], index);
    const attempts = (current.quiz?.attempts || 0) + 1;
    if (optionIndex === quiz.answer) {
        const points = attempts === 1 ? QUIZ_POINTS : Math.max(4, QUIZ_POINTS - (attempts - 1) * 3);
        patchStepLearning(activeLesson.id, index, { quiz: { ...(current.quiz || {}), passed: true, attempts, points } });
        quizFeedback[key] = { type: 'good', text: `Correct · +${points} pts. ${quiz.detail}` };
    } else if (attempts >= 2) {
        patchStepLearning(activeLesson.id, index, { quiz: { ...(current.quiz || {}), attempts, revealed: true } });
        quizFeedback[key] = { type: 'try', text: `Not quite. The answer is ${String.fromCharCode(65 + quiz.answer)}. ${quiz.hint} Use “Mark reviewed” to collect 2 pts.` };
    } else {
        patchStepLearning(activeLesson.id, index, { quiz: { ...(current.quiz || {}), attempts } });
        quizFeedback[key] = { type: 'try', text: `Try again. ${quiz.hint}` };
    }
    quizFeedback[key].chosen = optionIndex;
    renderLessonSteps(activeLesson);
    updateScoreUI();
    renderTutorials();
}

function reviewStepQuiz(index) {
    if (!activeLesson) return;
    guidedStepIndex = Math.max(0, Math.min(activeLesson.steps.length - 1, Number(index) || 0));
    const key = quizKey(activeLesson.id, index);
    const current = lessonLearning(activeLesson.id).steps?.[index] || {};
    if (current.quiz?.passed || !current.quiz?.revealed) return;
    patchStepLearning(activeLesson.id, index, { quiz: { ...current.quiz, passed: true, points: 2 } });
    quizFeedback[key] = { type: 'good', text: 'Reviewed · +2 pts. Revisit this check later to master it.' };
    renderLessonSteps(activeLesson);
    updateScoreUI();
    renderTutorials();
}

function insertStepCode(index) {
    if (!activeLesson) return;
    const snippet = codeLinesForStep(activeLesson, activeLesson.steps[index], index).join('\n');
    const area = lessonDom('lessonPlayground');
    if (!area) return;
    area.value = `${area.value.trimEnd()}\n\n${snippet}\n`;
    playgroundSource = area.value;
    updateLessonLineCount(area.value);
    switchWorkbenchTab('code');
    setPlaygroundStatus(`Step ${index + 1} snippet inserted`);
}

function updateScoreUI() {
    const allScore = totalLearningScore();
    const allMax = totalLearningMax();
    setLessonText('lessonScorePill', `${allScore} pts`);
    setLessonText('lessonNavScore', `${allScore} / ${allMax}`);
    if (!activeLesson) return;
    const score = lessonScore(activeLesson);
    const max = lessonMaxScore(activeLesson);
    const data = lessonLearning(activeLesson.id);
    const steps = activeLesson.steps || [];
    const learned = steps.filter((_, index) => data.steps?.[index]?.learned).length;
    const passed = steps.filter((_, index) => data.steps?.[index]?.quiz?.passed).length;
    const percent = max ? Math.round(score / max * 100) : 0;
    setLessonHtml('lessonScorePanel', `<div class="lesson-score-head">
            <span class="lesson-score-value"><i class="fa-solid fa-star mr-1"></i>${score} / ${max} learning points</span>
            <span class="text-[10px] text-slate-400">${percent}% · ${passed}/${steps.length} checks passed</span>
        </div>
        <div class="lesson-score-track"><div class="lesson-score-fill" style="width:${percent}%"></div></div>
        <div class="lesson-score-detail">Learned ${learned}/${steps.length} steps · Quiz ${passed}/${steps.length} · Complete lesson for +${COMPLETE_BONUS} bonus points. Each step gives +${LEARN_POINTS} when you understand it and up to +${QUIZ_POINTS} when you pass its quick check.</div>`);
    setLessonText('lessonModalLang', `Locale: ${currentLang || 'en'} · ${score}/${max} pts · ${learned}/${steps.length} learned · ${passed}/${steps.length} checks passed`);
}
