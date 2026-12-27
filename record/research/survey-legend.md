# Survey: the legend, and the colours of systems, roof edges and work (contract 495K, 2026-12-26)

"Read" means the page or the drawing itself was opened. "Search summary" means only the search
engine's words on it were read: it is a lead and nothing rests on it alone.

## 1. What it is called and where it stands

| Source | What it says | How it was seen |
|---|---|---|
| Autodesk Revit help, "About Color Fill Legends" (GUID-6D127F73) | Color fill legends "provide a key to the color representation"; there is one for pipes and one for ducts; it is put anywhere in the view | read |
| The same maker, "Values Displayed" of a legend: By View, or All | By View lists only what is in the view it stands on | search summary (user forum) |
| EagleView Premium report, Length Diagram (sample, residential) | The key is a row of colored words, each with its total length, at the head of the diagram; the north arrow is at the foot | read, picture and words |

So: the word is **Legend**. It lists **what is in this view**, each colour with its word and how
much of it there is. The U.S. National CAD Standard's own page for a legend's place on a sheet is
sold and was not read: nothing here is said to be from it.

## 2. Colours of systems

| System | Multnomah County, "MEP Color Mapping" (Revit standard; read) | University of Kentucky, 01 31 00 BIM requirements (read) |
|---|---|---|
| Supply air | 0,127,255 | 40,255,255 |
| Return air | 0,255,127 | 40,255,40 |
| Exhaust air | 103,165,82 | 255,160,0 |
| Domestic cold water | 0,63,255 | 31,120,78 |
| Domestic hot water | 255,60,60 | 126,193,107 |
| Sanitary | 255,127,0 | not given |
| Vent | 255,191,0 | not given |
| Power | 189,189,0 | 255,255,0 (electrical) |
| Lighting | 255,255,170 | not given |
| Refrigerant | not given | not given |

- The two owners do not agree with one another. There is no national table for what a coordination
  model is coloured: contractors set theirs at the start of a job (McCarthy's BIM execution plan
  template has the Appearance Profiler's colours filled in at kickoff; search summary).
- ASME A13.1 is for labels on pipe in a building: green for potable and other waters, yellow for
  flammable, brown for combustible, blue for compressed air (search summary of makers' pages; the
  standard is sold). It says what is **in** a pipe, not which system it is, and gives cold and hot
  water one colour. It is not used for the model.
- **The table followed is Multnomah County's**: it is the only one read that names every system the
  program has but refrigerant.
- **How far apart.** CIEDE2000, the distance of the CIE, between each two. The nearest two of
  Multnomah's own table, of the systems the program has, are Vent and Power: **16.5**. That is what
  a published standard keeps, and is the least taken here. (A study of map colours takes 10 as the
  least safe: ColorBrewer study, Springer 10.1007/BF03545377, search summary.)

## 3. A roof's edges

EagleView's Length Diagram (read): ridges heavy red, hips red, valleys blue and dashed, rakes
green, eaves black, flashing brown, parapets gray. The contract keeps the program's own colours,
which are the Roof tab's. Red is Unknown here (VISUAL.md A6), so a red ridge cannot be taken.

## 4. Work

Autodesk Revit help, "About Phase Filters" (GUID-92CF3963; read): the statuses are New, Existing,
Demolished, Temporary, each drawn its own way. In the maker's example existing is halftone,
demolished is dashed and new is as it is (search summary). The program draws them so already (call
178); what was missing was the words.

## 5. What was decided from it

1. The control is **Legend**; its rows are what this view draws, with the count.
2. The systems' colours: `docs/VISUAL.md`, "The colours of systems", with where each is the
   published colour, a paler or darker one of its hue, or the program's own, and why.
3. The roof's edges keep the Roof tab's words and colours.
4. New, Existing to remain, Demolish.
