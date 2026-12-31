# Dictation voice test: Wispr Flow vs local setups

The research report (`reports/Open source Wispr Flow alternatives.md`) found no fair test of Wispr Flow against free local dictation on the same audio. This plan runs that test on your voice, on your Windows 11 PC. Its recordings also become the first version of the eval set that the design says will choose Bob's default speech engine.

## The question and the decision rule

The question: does a free local setup produce text you would send as is, about as often as Wispr Flow does, without changing what you meant?

Write the decision rule down before you run anything, so the results can't move the goalposts. Suggested defaults (change them now if you disagree, not later):

A local setup is good enough for Bob's default if all of these hold:

1. Its sendable-as-is count is no more than 2 clips below Wispr's (out of 20).
2. It has no more meaning errors in total than Wispr, plus 1.
3. Its cleanup never drops or invents content in any clip.
4. Its median latency from releasing the key to text appearing is 1.5 s or less.

If no local setup passes, Bob's dictation needs more work before it can replace Wispr for you, and the per-category results show where.

## What gets compared

| Label | Setup | Cleanup |
|---|---|---|
| W | Wispr Flow, free tier, default settings | Wispr's cloud cleanup |
| H0 | Handy, Parakeet Unified EN model | None (raw text) |
| H1 | Handy, same model | Local LLM via Ollama: a small Qwen model (2B to 4B), thinking off |
| O | OpenWhispr, Parakeet, bundled local cleanup model | Built in, local |
| H2 (only with a GPU) | Handy, Whisper large-v3-turbo | Same as H1 |

H0 against W shows how much of Wispr's lead is recognition. H1 against H0 shows what local cleanup adds. O shows the zero-setup option. H2 checks whether Whisper handles your accent better than Parakeet, which the research hinted at for Indian English.

## The clips

Record 20 clips of 30 to 60 words each, about 1,000 words in total. With the 5 live latency clips (about 250 words) and a few retries, that stays under Wispr's free limit of 2,000 words a week. That limit comes from search snippets, and I haven't confirmed that the free tier includes Wispr's full cleanup, so check both on your Wispr account page first. Don't include anything private, since Wispr sends audio to its servers.

Use your own real content. Write the text first for scripted clips. For natural clips, speak freely and write down what you meant immediately afterwards.

| # | Category | Clips | Example of the kind of thing to say |
|---|---|---|---|
| 1 | Short chat message | 3 | "Hey, can we push the call to four thirty? Running late." |
| 2 | Email paragraph | 3 | A real email you might send, with a greeting and a sign-off |
| 3 | Prompt to a coding agent | 3 | "In server hands dot ts, retry the spawn three times, then log an error." |
| 4 | Technical words and names | 2 | Rust, Electron, npm, Tauri, WASAPI, a colleague's name, a company name |
| 5 | Numbers, dates, money | 2 | "Book it for the 14th of January at 9:45, budget 2,500 rupees." |
| 6 | Spoken list | 2 | "Three things: first, update the docs; second, run the tests; third, push." |
| 7 | Self-correction | 2 | "Send it Tuesday, no wait, Wednesday morning." |
| 8 | Natural speech with fillers and pauses | 2 | Talk through a problem without a script; "um", restarts and pauses are fine |
| 9 | Noisy room | 1 | Any category, with a fan, traffic or TV in the background |

Categories 7 and 8 are where cleanup matters most. Categories 4 and 5 are where recognition matters most.

## Fairness controls

- **Same audio for every setup.** Speaking each clip four times would change the audio each time, which tests your consistency, not the apps. Record each clip once as a WAV, then play the recording into every app through a free virtual audio cable such as VB-Audio Virtual Cable. Select the cable as the microphone in each app, or, if an app has no microphone setting, make it Windows' default input for that run.
- **One app at a time.** Quit every other dictation app before each run, including Bob's Phase 0 spike: it uses Ctrl+Win, the same key as Wispr. Give Handy and OpenWhispr their own hold keys.
- **Same target app.** Paste every result into the same plain text box: Notepad, or the app you dictate into most. Wispr adapts its style to the app it detects, so don't switch targets between setups.
- **Same dictionary everywhere.** Don't clear your Wispr dictionary: you're keeping Wispr, and you'd lose it. Write down its entries and add the same words to Handy and OpenWhispr instead, so every setup starts with the same vocabulary.
- **Blind scoring.** Score the outputs without knowing which setup wrote them. The scoring script (below) shuffles them and replaces setup names with random codes. Blinding is only partial: raw H0 output with its fillers is easy to recognise. The blinding still matters most where it works, between W, H1 and O.
- **No tuning on the test clips.** Run H1 and O with their default cleanup prompts. If you later tune a prompt or model, judge the tuned version on a fresh set of clips: tuning on these 20 and re-scoring them would flatter the local setup.
- **Order.** Run the setups in a different order for each half of the clips (W, H0, H1, O for clips 1 to 10; O, H1, H0, W for clips 11 to 20), so that warm-up or fatigue effects even out.

## Procedure

1. Install VB-Audio Virtual Cable, Handy, OpenWhispr and Ollama, and pull the Qwen model. Download the models before you start timing anything.
2. Make a test folder, for example `%USERPROFILE%\bob-eval\`, with `clips` and `outputs` folders inside it. Record the 20 clips with your usual microphone and save each in `clips` as `clipNN.wav` (clip01 to clip20), with a matching `clipNN.txt` holding the text you meant to produce, written as you would want it sent.
3. For each setup and each clip: hold the setup's key, play the clip into the cable, release the key about half a second after the clip ends, and wait for the paste. Keep one text file per setup in `outputs`, named after the setup's label (`W.txt`, `H0.txt`, `H1.txt`, `O.txt`, `H2.txt`). In it, put a line `## clip01`, then the pasted output under it, then `## clip02`, and so on. Paste outputs exactly as they came, even if they're empty or wrong.
4. For latency, also dictate 5 clips live into each setup while recording the screen and microphone with Xbox Game Bar (Win+Alt+R). Game Bar records only the active window, so keep the target app focused, and turn on microphone recording in Game Bar's capture settings. Do one untimed dictation first in each setup, because the first one after a model loads is slower. In a video editor (Clipchamp comes with Windows 11), measure the time between the end of your voice and the text appearing. This is the one part that uses live speech, because replay timing through the cable is hard to see on video. Write the times in `latency.csv` in the test folder, one row per live clip, with the header `setup,seconds` and the same labels as the outputs files (`W,0.8`).
5. Optionally, add `categories.csv` with the header `clip,category` (`clip01,chat`) to get results per category.
6. In PowerShell, from the Bob folder, run `node scripts/voice-test.ts blind "$env:USERPROFILE\bob-eval"`. It writes a shuffled `scoresheet.csv` and a `key.csv` that matches codes to setups. Don't open `key.csv`. It refuses to run a second time so that a sheet you've started can't lose its key; use `--force` only if you haven't scored anything.
7. Open `scoresheet.csv` in Excel or Google Sheets and fill in the score columns for every row, then save it as CSV under the same name.
8. Run `node scripts/voice-test.ts report "$env:USERPROFILE\bob-eval"`. It checks the sheet for blanks, deleted rows and contradictions, then writes `report.md` with totals per setup, a rough word error rate, median latency and the decision rule's verdict. To change a threshold, pass it explicitly, for example `--sendable-gap 1 --max-latency 1.2`.

## Scoring each output

| Measure | How to score |
|---|---|
| Sendable as is | Yes if you would send it without touching it; no otherwise |
| Edits | Number of words you would add, remove or change to make it sendable |
| Meaning errors | Edits that change the meaning: wrong name, wrong number, wrong word that makes sense in context, dropped negation |
| Formatting | For lists, emails and numbers only: pass if the structure is right (list items, paragraphs, digits) |
| Overreach | Yes if cleanup dropped content, added content you didn't say, or changed your tone in a way you wouldn't accept |
| Latency (live clips only) | Seconds from the end of speech to text appearing |

Meaning errors and overreach matter more than edit counts. A missing comma is an edit; "don't deploy" turning into "deploy" is a meaning error.

In the score sheet, write `y` or `n` for sendable and overreach, whole numbers for edits and meaning errors, and `pass`, `fail` or nothing (not applicable) for formatting. Blank edits count as 0 when the output is sendable; blank meaning errors count as 0 and blank overreach as `n`. The report refuses a row marked sendable that also has edits or meaning errors.

## Reading the results

- Twenty clips can show a large difference, not a small one. A 1-clip gap in the sendable count is noise. Treat the decision rule as a screen, not a proof.
- Look at results per category as well as in total. A setup can tie overall and still fail every self-correction clip, which would matter if you speak that way.
- If H0 is close to W but H1 isn't, local cleanup is the bottleneck: try a larger model or a better cleanup prompt before giving up on local.
- If H2 beats H0 clearly, Whisper suits your accent better and the speed cost may be worth it.
- Wispr changes over time. Note the date and Wispr version with the results.

## Keeping the recordings for Bob

Keep `clipNN.wav` and `clipNN.txt` as Bob's first eval set. Later, Bob's helper can replay them automatically and score each engine change against your scores from this run. Keep them out of git by default: they are your voice, and the repository may be public or become public. Store them in a local folder such as `%USERPROFILE%\bob-eval\`.

## What could make this test wrong

- **The cable lowers quality.** Virtual cables pass digital audio through unchanged, but a wrong sample rate setting can resample it. Set the cable and the recording to the same rate, and listen to one clip played back through the cable before starting.
- **An app ignores the cable.** If an app keeps using the real microphone, its output will be empty or wrong on every clip. Check the first clip for each setup before running the rest.
- **Clips that are too easy.** If every setup gets all 20 clips right, the test says nothing. Categories 4, 7, 8 and 9 exist to prevent that; make them as hard as your real use.
- **Wispr's limit runs out mid-test.** Run W first in each half, or check your remaining words before starting.
- **Scorer drift.** Scoring 80 to 100 outputs takes time, and standards slip. Score in one sitting, or re-score the first 10 at the end and check you get the same answers.
