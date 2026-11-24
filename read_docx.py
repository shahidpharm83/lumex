import docx
import sys

sys.stdout.reconfigure(encoding='utf-8')
doc = docx.Document('Lumex_SDK_Complete.docx')
for i, p in enumerate(doc.paragraphs):
    if p.text.strip():
        print(f"[{i}] {p.text}")
for t in doc.tables:
    for row in t.rows:
        print([cell.text.strip() for cell in row.cells])
