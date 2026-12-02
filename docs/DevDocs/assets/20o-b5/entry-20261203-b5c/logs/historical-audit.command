
python -B -X utf8 -c "import json,runpy; audit=runpy.run_path('tools/gates/b3-log-audit.py'); print(json.dumps(audit['audit_history'](),ensure_ascii=False,indent=2))"
