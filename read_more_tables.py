import docx
import sys

sys.stdout.reconfigure(encoding='utf-8')
doc = docx.Document('Lumex_SDK_Complete.docx')
for idx in range(10, len(doc.tables)):
    t = doc.tables[idx]
    print(f"\n--- TABLE {idx} ---")
    for row in t.rows[:5]: # print first 5 rows
        print([cell.text.strip().replace('\n', ' ') for cell in row.cells])
