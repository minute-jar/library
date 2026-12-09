import { describe, expect, it } from 'vitest';
import { shownLesson, shownQuestion, type Question } from './bank.ts';

const prompt = (text: string) => ({ text });

describe('a question of the bank format, as the item page shows it', () => {
	it('shows a typed answer, a blank to fill and a dictation with their accepted answers', () => {
		for (const type of ['typed_answer', 'fill_in_the_blank', 'dictation'] as const) {
			const question: Question = {
				type,
				id: 'go',
				prompt: { text: "Past of 'go'", read_aloud: { language: 'en', text: 'went' } },
				answers: ['went', 'gone'],
				explanation: 'A strong verb.'
			};
			expect(shownQuestion(question)).toEqual({
				prompt: "Past of 'go'",
				choices: [],
				answers: ['went', 'gone'],
				explanation: 'A strong verb.'
			});
		}
	});

	it('shows the choices of a multiple choice or listening question, and the correct one as its answer', () => {
		for (const type of ['multiple_choice', 'listening'] as const) {
			const question: Question = {
				type,
				id: 'see',
				prompt: prompt("Past of 'see'"),
				choices: [
					{ text: 'seed' },
					{ text: 'saw', correct: true },
					{ text: 'seen', correct: false }
				]
			};
			expect(shownQuestion(question)).toEqual({
				prompt: "Past of 'see'",
				choices: ['seed', 'saw', 'seen'],
				answers: ['saw'],
				explanation: undefined
			});
		}
	});

	it('shows the one answer of a numeric, expression or flashcard question', () => {
		const cases: [Question, string][] = [
			[{ type: 'numeric', id: 'half', prompt: prompt('1/2 = ?'), answer: 0.5 }, '0.5'],
			[{ type: 'expression', id: 'x', prompt: prompt('Expand 2(x+1)'), answer: '2x+2' }, '2x+2'],
			[{ type: 'flashcard', id: 'fr', prompt: prompt('Capital of France'), back: 'Paris' }, 'Paris']
		];
		for (const [question, answer] of cases) {
			expect(shownQuestion(question).answers).toEqual([answer]);
		}
	});

	it('shows the order, the sentence or the pairs that answer an ordering, a word bank or a matching', () => {
		const cases: [Question, string[]][] = [
			[
				{ type: 'ordering', id: 'o', prompt: prompt('In order'), items: ['one', 'two', 'three'] },
				['one', 'two', 'three']
			],
			[
				{
					type: 'word_bank',
					id: 'w',
					prompt: prompt('Build it'),
					answer: ['I', 'went', 'home'],
					distractors: ['go']
				},
				['I went home']
			],
			[
				{
					type: 'matching_pairs',
					id: 'm',
					prompt: prompt('Match'),
					pairs: [
						{ left: 'go', right: 'went' },
						{ left: 'see', right: 'saw' }
					]
				},
				['go: went', 'see: saw']
			]
		];
		for (const [question, answers] of cases) {
			expect(shownQuestion(question).answers).toEqual(answers);
		}
	});

	it('shows a question of a type it does not know by its prompt alone', () => {
		const later = { type: 'drawing', id: 'd', prompt: prompt('Draw a cat') } as unknown as Question;
		expect(shownQuestion(later)).toEqual({
			prompt: 'Draw a cat',
			choices: [],
			answers: [],
			explanation: undefined
		});
	});
});

describe('a lesson of the bank format, as the item page shows it', () => {
	it('shows its title and each card with its example', () => {
		expect(
			shownLesson({
				id: 'strong-verbs',
				title: 'Strong verbs',
				cards: [
					{ text: 'Their vowel changes.', example: 'sing, sang, sung' },
					{ text: 'Learn them.' }
				]
			})
		).toEqual({
			title: 'Strong verbs',
			cards: [
				{ text: 'Their vowel changes.', example: 'sing, sang, sung' },
				{ text: 'Learn them.', example: undefined }
			]
		});
	});
});
