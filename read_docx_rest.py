import docx
import sys

sys.stdout.reconfigure(encoding='utf-8')
doc = docx.Document('Lumex_SDK_Complete.docx')
for i, p in enumerate(doc.paragraphs[110:], 110):
    if p.text.strip():
        print(f"[{i}] {p.text}")
for t_idx, t in enumerate(doc.tables):
    print(f"\n--- TABLE {t_idx} ---")
    for row in t.rows:
        print([cell.text.strip().replace('\n', ' ') for cell in row.cells])
