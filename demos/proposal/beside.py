"""The homeowner's page three ways, word for word (demos/proposal.md, p9): what `buildos proposal` prints, what
`pdftotext -raw` reads off its PDF, and what a person reads in the body of the web page. Each is reduced to the words
in the order they are met, after the title and the day, which the web page carries in its head."""
import html.parser, re, sys

class Main(html.parser.HTMLParser):
    def __init__(self):
        super().__init__(); self.on = 0; self.foot = 0; self.words = []
    def handle_starttag(self, tag, attrs):
        self.on += tag == "main"; self.foot += tag == "footer"
    def handle_endtag(self, tag):
        self.on -= tag == "main"; self.foot -= tag == "footer"
    def handle_data(self, d):
        if self.on and not self.foot: self.words += d.split()

def lines(path):
    return [l for l in open(path, encoding="utf-8").read().replace("\f", "\n").split("\n") if l.strip()]

def body(ls):
    # The title and the day are the first two lines; a rule is no word.
    return [w for l in ls[2:] for w in l.split() if not re.fullmatch(r"[-_]{3,}", w)]

page = Main()
page.feed(open(sys.argv[3], encoding="utf-8").read())
text, pdf, web = body(lines(sys.argv[1])), body(lines(sys.argv[2])), page.words
bad = []
for name, other in (("the PDF", pdf), ("the web page", web)):
    if other != text:
        at = next((i for i, (a, b) in enumerate(zip(text, other)) if a != b), min(len(text), len(other)))
        bad.append("%s parts from the printed page at word %d: %r against %r (%d and %d words)" % (name, at, " ".join(other[at:at + 8]), " ".join(text[at:at + 8]), len(other), len(text)))
if bad or len(text) < 5:
    print("; ".join(bad) or "nothing to compare"); sys.exit(1)
print("%d words, the same on all three" % len(text))
