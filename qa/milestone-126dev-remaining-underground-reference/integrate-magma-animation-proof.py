from pathlib import Path
q=Path('qa/milestone-126dev-remaining-underground-reference')
s=(q/'integrate-animated-terrain-texture.py').read_text().split('# Actual source magma visible screenshot and frame interpolation sample.')[1]
s=s.replace('''            Renderer::capture(&dir.join(format!("native-underground-{label}.bmp")), 1280, 720)''','''            Renderer::capture(
                &dir.join(format!("native-underground-{label}.bmp")),
                1280,
                720,
            )''')
exec(s)
