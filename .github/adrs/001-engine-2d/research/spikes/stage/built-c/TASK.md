# Task

Build one small application with `stage`, a program that shows live scenes in a terminal. `PAGE.md` beside this file is all there is to know about it, `./stage` is the program.

`app/ask.py` shows the questions in `app/questions.json` that agents have for their owner. Open ones stand first and are easy to see, answered ones below them, paler, with the answer that was given. Each question has its `id` as id, and shows who asks and the text. Each answer of an open one is a button with the id `QUESTION/ANSWER`, as in `q2/short`. A click on it writes the answer into `questions.json` and moves the question to the answered ones. When another program adds a question, it appears within 2 seconds. It should look good: a person will look at it.
