const LEARN_POINTS = 5;
const QUIZ_POINTS = 10;
const COMPLETE_BONUS = 20;
const LEARNING_KEY = 'lumex.tutorial.learning.v2';
const STEP_STOP_WORDS = new Set(['the','and','for','with','from','into','that','this','your','you','are','use','using','via','all','each','one','two','when','then','over','across','only','after','before','in','of','to','a','an','is','it','as','on','by','or','be','at','not']);
let openLearnStepKey = null;
let openQuizKey = null;
let quizFeedback = {};
let guidedStepIndex = 0;

function learningData() {
    try { return JSON.parse(localStorage.getItem(LEARNING_KEY) || '{}') || {}; } catch { return {}; }
}

function saveLearningData(data) {
    try { localStorage.setItem(LEARNING_KEY, JSON.stringify(data)); } catch { }
}

function lessonLearning(id) {
    return learningData()[id] || { steps: {}, bonus: 0, completedAt: null };
}

function patchLessonLearning(id, patch) {
    const all = learningData();
    all[id] = { ...lessonLearning(id), ...patch };
    saveLearningData(all);
    return all[id];
}

function patchStepLearning(id, index, patch) {
    const current = lessonLearning(id);
    const steps = { ...(current.steps || {}) };
    steps[index] = { ...(steps[index] || {}), ...patch };
    return patchLessonLearning(id, { steps });
}

function quizKey(id, index) { return `${id}::${index}`; }

function lessonMaxScore(lesson) {
    const count = Array.isArray(lesson.steps) ? lesson.steps.length : 0;
    return count * (LEARN_POINTS + QUIZ_POINTS) + COMPLETE_BONUS;
}

function lessonScore(lesson) {
    const data = lessonLearning(lesson.id);
    let score = data.bonus ? COMPLETE_BONUS : 0;
    (lesson.steps || []).forEach((_, index) => {
        const step = data.steps?.[index] || {};
        if (step.learned) score += LEARN_POINTS;
        if (step.quiz?.passed) score += step.quiz.points || QUIZ_POINTS;
    });
    return score;
}

function lessonQuizPassed(lesson) {
    const data = lessonLearning(lesson.id);
    return (lesson.steps || []).every((_, index) => Boolean(data.steps?.[index]?.quiz?.passed));
}

function totalLearningScore() {
    return fullTutorials.reduce((total, lesson) => total + lessonScore(lesson), 0);
}

function totalLearningMax() {
    return fullTutorials.reduce((total, lesson) => total + lessonMaxScore(lesson), 0);
}

function stepKeywords(step) {
    return (String(step || '').toLowerCase().match(/[a-z][a-z0-9_]+/g) || [])
        .filter(word => !STEP_STOP_WORDS.has(word) && word.length > 2);
}

function codeLinesForStep(lesson, step, index) {
    const lines = String(lesson.code || '').split(/\r?\n/);
    const words = stepKeywords(step);
    const ranked = lines.map((line, position) => {
        const lower = line.toLowerCase();
        let score = words.reduce((sum, word) => sum + (lower.includes(word) ? 2 : 0), 0);
        if (/^\s*(public\s+)?(fn|store|screen|class|struct)\b/.test(line)) score += 1;
        if (/^\s*(const|let|var|state)\s/.test(line)) score += 1;
        return { line, position, score };
    }).filter(item => item.score > 0).sort((a, b) => b.score - a.score);
    const chosen = ranked.slice(0, 4).sort((a, b) => a.position - b.position).map(item => item.line);
    return chosen.length ? chosen : lines.slice(0, 4);
}
