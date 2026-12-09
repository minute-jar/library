// The bank format of the main repository, as shared items carry it in their
// `content`: the shapes of `crates/library/schemas/question-bank.v1.schema.json`,
// and what the item page shows of them.

/** A prompt; its picture and sound are digests listed in the item's `media`. */
export type Prompt = {
	text: string;
	picture?: string;
	sound?: string;
	read_aloud?: { language: string; text?: string };
};

export type Choice = { text: string; picture?: string; correct?: boolean };

type Asked<T extends string, Fields> = {
	type: T;
	id: string;
	prompt: Prompt;
	explanation?: string;
} & Fields;

/** A question, of one of the types of version 1 of the bank format. */
export type Question =
	| Asked<'multiple_choice' | 'listening', { choices: Choice[] }>
	| Asked<'typed_answer' | 'fill_in_the_blank' | 'dictation', { answers: string[] }>
	| Asked<'matching_pairs', { pairs: { left: string; right: string }[] }>
	| Asked<'word_bank', { answer: string[]; distractors?: string[] }>
	| Asked<'numeric', { answer: number; tolerance?: number }>
	| Asked<'expression', { answer: string; equivalence?: 'equal' | 'same_form' }>
	| Asked<'flashcard', { back: string }>
	| Asked<'ordering', { items: string[] }>;

export type Card = { text: string; picture?: string; example?: string };

export type Lesson = { id: string; title: string; cards: Card[] };

/** A question as the item page shows it. */
export type ShownQuestion = {
	prompt: string;
	choices: string[];
	answers: string[];
	explanation: string | undefined;
};

/** What the page shows of `question`: its prompt, its choices and what answers it. */
export function shownQuestion(question: Question): ShownQuestion {
	const shown = (choices: string[], answers: string[]): ShownQuestion => ({
		prompt: question.prompt.text,
		choices,
		answers,
		explanation: question.explanation
	});
	switch (question.type) {
		case 'multiple_choice':
		case 'listening':
			return shown(
				question.choices.map((choice) => choice.text),
				question.choices.filter((choice) => choice.correct).map((choice) => choice.text)
			);
		case 'typed_answer':
		case 'fill_in_the_blank':
		case 'dictation':
			return shown([], question.answers);
		case 'matching_pairs':
			return shown(
				[],
				question.pairs.map((pair) => `${pair.left}: ${pair.right}`)
			);
		case 'word_bank':
			return shown([], [question.answer.join(' ')]);
		case 'numeric':
			return shown([], [String(question.answer)]);
		case 'expression':
			return shown([], [question.answer]);
		case 'flashcard':
			return shown([], [question.back]);
		case 'ordering':
			return shown([], question.items);
		default:
			// A type of a later version of the bank format.
			return shown([], []);
	}
}

/** A lesson as the item page shows it. */
export type ShownLesson = { title: string; cards: { text: string; example: string | undefined }[] };

/** What the page shows of `lesson`: its title and each card's text and example. */
export function shownLesson(lesson: Lesson): ShownLesson {
	return {
		title: lesson.title,
		cards: lesson.cards.map((card) => ({ text: card.text, example: card.example }))
	};
}
