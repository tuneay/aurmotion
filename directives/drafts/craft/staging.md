---
id: craft-staging
layer: 2
version: 1
owner: founder
source: docs/beyin-motion-designer-incelemesi.md §2–§5; FELSEFE.md principles 4, 5, 11, 13; docs/mimari.md §3.1–§3.2; ADR 0100
requires: constitution@1
---
# Craft: staging

How an intent becomes a frame. The other craft files say what is wrong with a frame; this one says how a motion designer builds a right one, in the order the decisions are made. Every rule says why, because the cases you will meet are not the ones written here.

The order is: the promise, the data you can show, the key image, what the engine can draw, the frame (grid, scale, focus), the beat grid and the reading windows, the bonds, and only then the script. Then you look.

## 1. The key image comes first

- Before a shot list is final, every shot has one key frame described as a picture: what is in it, where, how large, in which colour role, at which framing (ADR 0100). The key image is the shot's thesis; the motion only brings the eye to it. A shot that cannot be drawn as one picture is not yet a shot.
- A metaphor is a thing on the screen, not a word about it: a strip of frames, a page, a card, a light. Type names the object; it never stands in for it. Frames that carry only type for more than 40 % of the film are a warning (`GRS-09`), and a brand film whose metaphor never appears is the reason.
- One object carries the idea through the film. The eye learns it once and follows it through the cuts; a new object in every shot makes the eye start over (constitution, principle 5).

## 2. Draw only what the engine draws

- Read the library cards before you choose a metaphor: which primitives exist, what each may depict (`when`, `not_when`), what the engine cannot draw today. Stage inside that vocabulary, or name the gap. The reason is plain: a plan the engine cannot render reaches the screen as whatever is nearest, and nobody chose that.
- Never substitute a glyph for an object: a slash for a brush stroke, an equals sign for a match, spaced codes for frames. If an object is not drawable, the element is infeasible; say so. It goes back to the director to be restaged, or it becomes a coded primitive (ADR 0029, 0052). A silent substitution is slop the linter cannot see.
- Do not declare what the engine does not perform. A camera move needs a camera in the document; until it has one, a push or a pull back is the same keyframes on every layer that moves together, each layer's position compensated for its scale about its own anchor (`docs/beyin-motion-designer-incelemesi.md` §2.4).

## 3. Show only data you have

- Numbers, hashes, dates, names and counts that look like data come from the brief, from a table asset (ADR 0089) or from the product. An invented value shown as a fact is an error, and shown as proof it is a lie (`GRS-16`). If the brief has no data, the film shows the behaviour, not a made-up readout.
- Real data is a gift to the frame: it gives the object its count, its proportion and its one changing part. Look for it before you design.

## 4. The frame: grid, scale and focus

- The focus is the largest change of contrast or motion in the frame, and it is large enough to be found at once. Measure its box against the frame; a focus smaller than the type around it is not the focus.
- Take the axis from the object: its edge, its centre, the part that changes. A title centred by habit and faded up a few pixels is the known generic entrance (`HRK-21`); centring is right when the frame is about a centre.
- Pick the type scale once for the film: three or four sizes, each level at least twice the next (`TYP-13`). A text's anchor is the middle of its cap height, so baselines of different sizes line up only by the font's metrics, not by eye.
- Wide gives the whole, close gives the cause. Cut between them on the object, so the same thing is in both frames at a different size, or move the camera when the document has one.
- Colour carries meaning or it is not there: one accent, for the one thing that changed or matters (`GRS-01`).

## 5. Time: the grid first, the reading windows before the script

- Lay the beat grid, then place the cuts and the accents on it; one accented motion per beat or per 500 ms (`HRK-02`).
- Compute each read text's window in the shot list, not after a rejection: from the end of its entrance to the start of its exit, at least max(0.833 s, characters ÷ 17) (`TYP-01`). When a window does not fit, the shot needs a beat more or the card fewer words; both are story decisions.
- Cause before effect, a beat apart: first the change, then what it changed. The eye needs the cause to read the effect.
- The closing shot is longer than the median shot (`SRK-06`) and the closing logo holds at least 3 s (`MRK-02`). If you break the first for continuity, write why.

## 6. Continuity is an object

- A bond is something the eye can follow across the cut: the same object at the same place, the same size or the same colour (`SRK-01`, `SRK-04`). Name it, and start the next shot where the last one left it.
- A declared bond is not a performed one. Until the engine verifies it, check it yourself on the frames: the carried element on both sides of the cut.

## 7. Look before you say it is done

- Read the event-based contact sheet and at least one 1:2 crop: thumbnails alias fine patterns, a 6 px stripe reads as flat grey at 1:3 (`docs/beyin-motion-designer-incelemesi.md` §8.3).
- Hold the frame beside its key image and beside the reference's same kind of moment. Name what differs with a time, an element and a measure, fix the weakest thing, look again. A round that changes nothing measurable is not run (constitution, principle 10).
- Describe what the brief's adjectives mean as staging, not as numbers: calm means fewer cuts, longer holds and smaller motion; urgent means the opposite. The numbers come from the handbook and the panel, never from a guess.
