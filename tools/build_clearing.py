#!/usr/bin/env python3
"""Rebuild the authored clearing. No runtime generation or external assets.

Shapes and groves below are deliberately composed around the path, pond and cabin.
Integer variation only breaks repeated woodland edges; committed JSON is the runtime map.
"""
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
W = H = 100
rows = [['g'] * W for _ in range(H)]

def ellipse(x, y, cx, cy, rx, ry):
    return ((x-cx)/rx)**2 + ((y-cy)/ry)**2

def put(x, y, terrain):
    if 0 <= x < W and 0 <= y < H:
        rows[y][x] = terrain

def trail(points, width):
    for (ax, ay), (bx, by) in zip(points, points[1:]):
        steps = max(abs(bx-ax), abs(by-ay)) * 4
        for i in range(steps+1):
            x = ax+(bx-ax)*i/steps
            y = ay+(by-ay)*i/steps
            for ty in range(int(y-width)-1, int(y+width)+2):
                for tx in range(int(x-width)-1, int(x+width)+2):
                    if (tx-x)**2+(ty-y)**2 <= width**2:
                        put(tx, ty, 'd')

# Continuous woods with broad scalloped meadow edges, rather than scattered obstacles.
for y in range(H):
    for x in range(W):
        meadow = min(ellipse(x,y,49,49,29,23), ellipse(x,y,63,39,18,16),
                     ellipse(x,y,66,67,20,15), ellipse(x,y,32,48,18,17))
        edge = 1 + 0.035*math.sin(x*.7+y*.4) + 0.06*math.sin(y*.5-x*.13)
        if meadow > edge:
            # Irregular stands with small gaps, not a checkerboard or uniform scatter.
            if (x*13+y*7+(x//4)*3+(y//5)*11)%13 < 8:
                rows[y][x] = 't'
        if x < 2 or y < 2 or x > 97 or y > 97:
            rows[y][x] = 't'

# Groves frame the landmarks without fencing off the main meadow.
for cx,cy,rx,ry in [(43,34,7,5),(77,48,6,8),(48,63,7,4),(22,35,5,6),
                    (21,61,6,5),(83,67,4,6),(40,72,5,5),(57,26,5,4)]:
    for y in range(cy-ry,cy+ry+1):
        for x in range(cx-rx,cx+rx+1):
            if ellipse(x,y,cx,cy,rx,ry)<1 and (x*5+y*3)%7<4:
                put(x,y,'t')

# An old through-route, cabin branch, pond approach and southern homestead branch.
trail([(49,2),(51,14),(53,24),(50,34),(48,43),(49,51),(45,59),(42,70),(45,81),(48,97)],1.6)
trail([(48,45),(54,45),(59,44),(65,43),(65,41)],1.35)
trail([(48,51),(43,52),(39,54),(36,54)],1.2)
trail([(44,69),(53,72),(60,73),(68,70)],1.25)
trail([(49,50),(54,52),(60,53),(66,52),(70,49)],0.9)

# A kidney-shaped pond with a shallow inlet and uneven shore.
for y in range(35,62):
    for x in range(17,42):
        water=min(ellipse(x,y,29,47,9,9),ellipse(x,y,33,50,7,7),ellipse(x,y,26,44,6,5))
        notch=ellipse(x,y,37,42,4,4)<1
        if water < 1 + .05*math.sin(x*1.2+y*.8) and not notch:
            put(x,y,'w')

# Keep the original lit room and second cabin footprint/door connectivity intact.
for left,top in [(60,34),(64,61)]:
    for y in range(top,top+9):
        for x in range(left,left+12):
            put(x,y,'#' if x in (left,left+11) or y in (top,top+8) else '.')
    put(left+5,top+8,'.')
for x in range(73,81): put(x,57,'f')
for y in range(58,62): put(80,y,'f')
for x in range(35,43): put(x,67,'f')
# Missing fence panels are literal walkable gaps.
put(76,57,'g'); put(39,67,'g')

assets=[]
def asset(kind,x,y,variant=0):
    assets.append(dict(id=kind,at=[x,y],variant=variant))

# Cabin: reading/sleeping area west, dining area east, open entry and central rug.
for args in [('bed',61,35),('shelf',68,35),('table',67,38),('chair',69,39),
             ('rug',64,38),('lamp',65,38),('stove',70,39),('barrel',61,40),
             ('window',62,34),('window',68,34),('window',61,42),('window',69,42),
             ('steps',64,43),('crate',72,40),('barrel',73,40),('lantern_post',67,43),
             ('bed',65,62),('shelf',72,62),('table',70,65),('chair',72,66),
             ('rug',68,65),('stove',74,66),('window',66,61),('steps',68,70),
             ('log',40,39),('stump',43,41),('dead_tree',39,35),
             ('cart',73,54),('sign',51,46),('rock',35,56),('small_rock',34,57),
             ('rock',23,54),('rock',37,40),('broken_fence',78,57),
             ('log',53,62),('roots',43,37),('roots',77,46),('stump',77,60)]:
    asset(*args)
# Purposeful understory clusters at the grove margins, shoreline and foundation.
for kind,points in [
    ('fern',[(40,42),(41,43),(42,42),(45,36),(44,38),(76,45),(75,46),(75,47),(38,56),(39,56),(25,35)]),
    ('bush',[(42,40),(44,35),(75,43),(77,44),(59,40),(72,37),(73,38),(22,39),(23,38)]),
    ('tall_grass',[(40,44),(41,45),(38,53),(39,54),(37,55),(60,43),(62,43),(71,42),(72,43),(77,58)]),
    ('moss',[(35,57),(36,56),(23,55),(24,54),(38,40),(43,40),(54,63)]),
    ('flowers',[(48,46),(47,46),(47,47),(55,47),(56,47),(36,36),(37,36),(70,44)]),
    ('leaves',[(43,38),(44,39),(45,40),(53,63),(54,64),(76,47),(78,48)]),
    ('short_grass',[(46,49),(45,50),(46,52),(53,51),(54,51),(56,52),(57,52)])]:
    for i,(x,y) in enumerate(points):asset(kind,x,y,i%3)

# Blocking props use the same collision footprint the renderer declares.
# Clear only their support cells, keeping the authored water/building structure intact.
for a in assets:
    if a['id'] in {'log','rock','small_rock','stump','dead_tree','cart','sign','lantern_post','crate','barrel'}:
        x,y=a['at']
        if a['id']=='dead_tree':x+=1;y+=2
        if a['id']=='sign':y+=1
        if a['id']=='lantern_post':y+=2
        if rows[y][x] not in '.#w':put(x,y,'g')

data=dict(width=W,height=H,spawn=[49.5,50.5],rows=[''.join(r) for r in rows],assets=assets)
for name,spawn in [('map.json',[49.5,50.5]),('showcase.json',[49.5,50.5])]:
    data['spawn']=spawn
    (ROOT/'assets'/name).write_text(json.dumps(data,indent=2)+'\n')
