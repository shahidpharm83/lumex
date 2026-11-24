import docx
import sys

sys.stdout.reconfigure(encoding='utf-8')
doc = docx.Document('Lumex_SDK_Complete.docx')
for idx, t in enumerate(doc.tables[6:], 6):
    print(f"\n--- TABLE {idx} ---")
    for row in t.rows:
        print([cell.text.strip().replace('\n', ' ') for cell in row.cells])
