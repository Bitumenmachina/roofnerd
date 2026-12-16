# One model, several parties, copies coming back together (survey, 2026-12-16)

Every claim carries the page it came from. Quoted words are the makers' or standard's own, a few at a time.
"Not confirmed" means no page read said it. Some pages were read through a summarising page reader; a
search-only source is marked "(search summary)".

## 1. Who is responsible for which part of a model

- AIA G202-2013 (Project BIM Protocol Form) "assigns authorship of each model element by project milestone" and "establishes the requirements for model content at five levels of development", with the authorised uses at each level. The Model Element Table is in Section 3.3 and can follow UniFormat, OmniClass or no preset system; elements outside the system go at the end. https://help.aiacontracts.com/hc/en-us/articles/1500010352362-Instructions-G202-2013-Project-Building-Information-Modeling-Protocol-Form
- "Model Element Author": the party "responsible for developing the content of a specific Model Element to the LOD required for a particular phase", named in the Model Element Table (AIA E202-2008 wording, Section 4.3; search summary of https://content.aia.org/sites/default/files/2016-09/AIA-E202-2008-Free-Sample-Preview.pdf , PDF not read; the E203 wording itself: not confirmed).
- G204-2022 "Model Element Table" is the full UniFormat table, G205-2022 the short one; G204 "is also not an agreement" but a form recording the LOD decisions. https://help.aiacontracts.com/hc/en-us/articles/7922118317715-FAQs-G204-2022-Model-Element-Table (search summary).
- The five levels, from the BIMForum specification as summarised by search: LOD 100 (symbol or generic), 200 (generic, approximate), 300 (specific, defined), 350 (added by BIMForum "for trade coordination", with interfaces to other systems), 400, 500 (field-verified). The document's text is copyrighted and not reproduced here; the exact wording is not confirmed. https://www.nibs.org/files/pdfs/nbimsv3/NBIMS-US_V3_2.7_LOD_Specification_2013.pdf (search summary) and https://agc.org/news/2013/09/24/bimforum-releases-level-development-specification .
- BIM execution plan's responsibility matrix: not read; not confirmed from a source. The Model Element Table above is the contract form of the same idea (element by milestone, who authors it, to what level).

## 2. How IFC records who made or changed a thing

- IfcOwnerHistory names the owning user and application, with a state, a change action, a last-modified date, a last modifying user and application (attributes as listed in search summary of https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/lexical/IfcOwnerHistory.htm ; the official page returned 403 when fetched, so attribute-by-attribute wording is not confirmed). It is built from IfcPersonAndOrganization (a person, an organisation, roles) and IfcApplication (developer, version, identifier): https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/concepts/Object_Attributes/Revision_Control/content.html (search summary).
- Rule as the 4.3 page states it: if a last-modified date is given and no ChangeAction, the action is taken as UNDEFINED; if both, "ChangeAction applies to the LastModifiedDate value". The older IFC4 page is stricter (search summary), so version matters. The ChangeAction values themselves (for example ADDED, DELETED, MODIFIED, NOCHANGE): not confirmed from a page read.
- A buildingSMART forum thread says IfcOwnerHistory exists for interaction between CDE or model server systems and applications: https://forums.buildingsmart.org/t/ifcownerhistory/2246 (search summary).
- GlobalId: type IfcGloballyUniqueId, "STRING (22) FIXED", a compressed 128-bit identifier, referenced by IfcRoot, required on all IFC object instances; characters 0-9, A-Z, a-z, "_" and "$". https://standards.buildingsmart.org/IFC/RELEASE/IFC4_1/FINAL/HTML/schema/ifcutilityresource/lexical/ifcgloballyuniqueid.htm (search summary). Holding across files is its purpose; a page saying "the same GlobalId in two files is the same thing" in those words: not confirmed.

## 3. BCF: issues passed without merging models

From buildingSMART's BCF-XML documentation, https://github.com/buildingSMART/BCF-XML/blob/master/Documentation/README.md :
- Topic (markup.bcf), required: `Guid` (lowercase UUID), `TopicType`, `TopicStatus` (both from lists in extensions.xml), `Title`, `CreationDate`, `CreationAuthor`. Optional: `Priority`, `Labels`, `Stage`, `DueDate`, `AssignedTo` (email recommended), `Description`. Set only after edits: `ModifiedDate`, `ModifiedAuthor`. (The page read was the current documentation; an older revision of the document, https://github.com/BuildingSMART/BCF/blob/1d3ad49bced7f27135c5ce4ca6ac3591ad1057b8/Documentation/README.md , lacked several of these, so version matters.)
- Comment: `Guid`, `Date`, `Author`; text or viewpoint (one at least); optional `ModifiedDate`, `ModifiedAuthor`.
- Viewpoint (.bcfv): components named by `IfcGuid` and/or `AuthoringToolId`; `Selection`, `Visibility`, `Coloring`; one camera (orthogonal or perspective); optional clipping planes, lines; a snapshot image. "Viewpoints should not change once created."
- Nothing in a topic holds the model itself: it points at things by id. Trimble's help describes topics with description, status, priority, assignees, comments: https://help.trimble.com/en/trimble-connect/trimble-connect/connect-for-browser/bcf-topics (search summary).

## 4. How tools bring copies back together

**Revit worksharing** (https://help.autodesk.com/cloudhelp/2025/ENU/Revit-Collaborate/files/GUID-7AF97381-C703-4ACE-8153-E328605CB018.htm and https://help.autodesk.com/cloudhelp/2025/ENU/Revit-Collaborate/files/GUID-27E3B22D-79D3-44F5-A630-6E5F614585B4.htm):
- Central model and local copies; "Synchronize with Central" sends your changes and copies teammates' changes into your local model. An optional comment up to 1000 characters, viewable through "Show History".
- Ownership: changing an element "borrows" it; your name shows as borrower in the Worksets dialog and in the "Edited by" property. If another user owns it you cannot edit; a dialog offers "Place Request"; requests "are automatically granted if the owner synchronizes ... and relinquishes the element". Check boxes choose whether to relinquish worksets and elements on sync. Dialog on close: "Relinquish elements and worksets" or "Keep ownership of elements and worksets". Manual: "Make Elements Editable".
- Changes list (added, changed, deleted): not shown by this page. Conflict: the page says if you edit the same elements as someone else "you may need to resolve conflicts"; prevented in advance by the borrow lock. Changes are not taken one by one.

**Archicad Teamwork** (https://help.graphisoft.com/AC/27/INT/_AC27_Help/080_Collaboration/080_Collaboration-26.htm ; Send/Receive and Release behaviour from search summary of https://help.graphisoft.com/AC/21/INT/AC21Help/05_Collaboration/05_Collaboration-13.htm ):
- Reservation states: "Unreserved", "Reserved by you", "Reserved by another user" (locked "until you release it"). Auto-reserve on starting to modify. A warning appears if another user holds it.
- "Send" and "Receive" are separate; Receive keeps unsent local edits; release before send prompts "Send and Release"; "Reload Project from Server" discards local work. No list of added, changed, deleted read. Requesting a held element: "page doesn't describe a request process".

**Navisworks** (https://help.autodesk.com/cloudhelp/2020/ENU/Navisworks/files/GUID-79DE7F56-59CF-4786-A31D-170E11BF89EC.htm): Merge combines files into one; "Any duplicate geometry or markup is removed when merged"; when files reference the same models only one set loads and review markup (tags, viewpoints, comments) from each is kept. Append adds a file to the open scene and is not defined on that page; a forum answer says append for design files, merge for project files (https://forums.autodesk.com/t5/navisworks-forum/append-vs-merge/td-p/4344855, search summary). No changes list or conflict display read.

**Bluebeam**: the Markups list tracks each markup with author, date, colour, comments (https://support.bluebeam.com/no/user-manual/menus/window/markups-list.html , search summary); "Checkmark" column makes it a checklist. Studio Sessions: a finalised session's markups come into Procore with "author names and timestamps ... preserved" (https://support.procore.com/products/online/user-guide/project-level/specifications/tutorials/view-bluebeam-studio-markups-in-the-unified-viewer , search summary). A per-session add/edit/delete log with user and time is claimed only by a blog (https://novedge.com/blogs/design-news/bluebeam-tip-markup-history-for-audit-trails-in-bluebeam-revu): not confirmed from Bluebeam.

**Word** (https://support.microsoft.com/en-us/word/combine-document-revisions , https://support.microsoft.com/en-us/word/compare-and-merge-two-versions-of-a-document ; search summary): "Review > Compare > Combine" of Original and Revised; "Label unmarked changes with" a name; results as tracked changes; "Accept/Reject and Move to Next" steps through one by one, or "Accept All Changes"; if both changed the same text to two phrases, "both edits will appear". Excel's compare or merge: not read, not confirmed.

**Speckle** (viewer diff, https://docs.speckle.systems/developers/viewer/extensions/diff-extension-api): `diff()` returns four lists: "unchanged", "added", "removed", "modified" (as pairs, current first, incoming second); colours red removed, yellow modified, green added. The .NET guide indexes by `applicationId` (name as fallback) and counts added, removed and unchanged: https://docs.speckle.systems/developers/sdks/dotnet/guides/compare-two-model-versions (search summary). Docs also say the viewer's older "View changes" is deprecated (search summary of https://docs.speckle.systems/3d-viewer/compare-versions). Speckle is server-based; a serverless form: not confirmed.

## 5. A subcontractor or supplier works on their part and sends it back

- Buildertrend bid request (https://buildertrend.com/help-article/bids-overview/): sent: package title, due date, description, attachments, line items "typically tied to your cost codes" each with title, description, cost type, quantity and unit preset or left blank; invitation by email. Back: a price per line item, quantity and unit if not preset, details, attachments, then confirmation. Statuses: "In Progress", "Submitted", "Declined", "Approved". Comparison labels "Lowest", "Not Priced". Editing a released package resets bids to "In Progress". Approve, then create a Purchase Order.
- Procore bid management (https://support.procore.com/products/online/user-guide/project-level/bidding/tutorials/about-bid-management-enhanced-experience , search summary): bid package, then a "bid form" (sections and line items) before bidders are added; bidders log in to retrieve documents and submit; "bid leveling" compares side by side and exports CSV.
- STACK: "Invite" distributes a project and its plan sheets so third parties do "their own markups and measurements"; "Share" is read-only (search summary, https://www.stackct.com/faq). How their work returns: not confirmed.
- PlanSwift: exports to Excel, PDF, CSV, XML, HTML; a competitor calls the Excel export a snapshot (https://www.planswift.com/planswift-features/ , search summary). A subcontractor return format: not confirmed. Bluebeam: see section 4.
- JobTread bids/quotes: https://jobtread.com/features/bidding (listed, not read).

## 6. Stable identity

- IFC GlobalId, section 2 above: a fixed 22-character string from a 128-bit id, on every object.
- BCF `Guid`: lowercase UUID on topic, comment and viewpoint; components referenced by `IfcGuid` or `AuthoringToolId` (BCF page above).
- Speckle: elements matched across versions by `applicationId`, name as fallback (page above); a modified object is "an added and a removed object [that] share the same applicationId" in a community tutorial (https://speckle.community/t/version-diffing-with-python-part-1/5614, search summary).
- Revit's own element ids and Archicad's: not confirmed.

## The common pattern, in their words

Out: one shared central or one file; each person works in a local copy ("local", "Send"/"Receive", "Place Request", "Invite").
While working: a thing is claimed before it is changed ("borrow", "Reserve"; shown as "Edited by" / "Reserved by another user"), or markups carry an author and time (Bluebeam, Word's tracked changes).
Back: "Synchronize with Central" / "Send and Receive" / "Combine" / "Submit" (a bid) ; others' changes come in, yours go out; a note on the sync ("Comment"); a history ("Show History").
Seen: changes as "added", "removed", "modified", "unchanged" (Speckle), tracked changes with a name label (Word), markups list by author (Bluebeam), bids side by side with "Lowest" and "Not Priced" (Buildertrend, Procore).
Taken: one by one ("Accept/Reject and Move to Next") or all ("Accept All Changes"); a bid is "Approved" by the owner, one at a time.
Disagreement: prevented by the claim; if it still happens, both shown (Word) or "resolve conflicts" (Revit); a request to the holder ("Place Request").

What every one of these does that a program without them lacks:
1. A stable id on each thing so two copies can be matched (GlobalId, Guid, applicationId).
2. A name and a time on each change (CreationAuthor, ModifiedAuthor, Author, "Edited by", Show History).
3. A list of what differs, in four words: added, removed, modified, unchanged, with a way to take each change or all.
4. A way to say who owns a thing now (borrow, reserve, "Assigned to"), or both edits are shown, never one silently dropped.
5. Issues and answers that point at things by id without carrying the model (BCF; bid lines tied to cost codes).
