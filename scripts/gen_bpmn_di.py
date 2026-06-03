#!/usr/bin/env python3
"""给缺少 BPMN DI(图形信息)的 *.bpmn20.xml 自动生成分层布局并注入 <bpmndi:BPMNDiagram>。

纯标准库、零依赖、离线。原 <process> 语义内容一字不动,只在 definitions 末尾追加 DI 块,
并在根标签补 bpmndi/omgdc/omgdi 命名空间声明。布局为「最长路径分层 + 层内垂直居中堆叠」,
边界事件(boundaryEvent)的出边在分层时透明化到宿主节点,使超时/异常支线落在宿主右侧而非最左。

用法:
  gen_bpmn_di.py FILE...            # dry-run,打印分层布局概览(不写文件)
  gen_bpmn_di.py --write FILE...    # 写回文件(已含 DI 的跳过,除非 --force)
  gen_bpmn_di.py --check FILE...    # 校验 DI 完整性(Shape/Edge 数与 bpmnElement 引用)
"""
import sys
import re
import xml.etree.ElementTree as ET
from collections import defaultdict

DI_NS = 'http://www.omg.org/spec/BPMN/20100524/DI'
DC_NS = 'http://www.omg.org/spec/DD/20100524/DC'
DDI_NS = 'http://www.omg.org/spec/DD/20100524/DI'

EVENT_TAGS = {'startEvent', 'endEvent', 'boundaryEvent',
              'intermediateCatchEvent', 'intermediateThrowEvent'}
GATEWAY_TAGS = {'exclusiveGateway', 'parallelGateway', 'inclusiveGateway',
                'eventBasedGateway', 'complexGateway'}
TASK_TAGS = {'userTask', 'serviceTask', 'scriptTask', 'manualTask', 'receiveTask',
             'sendTask', 'businessRuleTask', 'task', 'callActivity', 'subProcess', 'transaction'}
NODE_TAGS = EVENT_TAGS | GATEWAY_TAGS | TASK_TAGS

# 布局参数(中心坐标)
COL_W = 190    # 层间距
ROW_H = 120    # 行间距
X0 = 150       # 第一层中心 x
CY = 320       # 主线中心 y


def size_of(t):
    if t in EVENT_TAGS:
        return (36, 36)
    if t in GATEWAY_TAGS:
        return (50, 50)
    return (110, 70)   # task 类


def ln(tag):
    return tag.split('}', 1)[1] if '}' in tag else tag


def parse_proc(path):
    raw = open(path, encoding='utf-8').read()
    root = ET.fromstring(raw)
    proc = next((e for e in root.iter() if ln(e.tag) == 'process'), None)
    if proc is None:
        raise SystemExit(f'{path}: 找不到 <process>')
    nodes, order, flows = {}, [], []
    for e in proc.iter():
        t = ln(e.tag)
        if t in NODE_TAGS:
            nid = e.get('id')
            if nid and nid not in nodes:
                nodes[nid] = {'type': t, 'name': e.get('name', '') or '',
                              'attached': e.get('attachedToRef')}
                order.append(nid)
        elif t == 'sequenceFlow':
            fid, s, tg = e.get('id'), e.get('sourceRef'), e.get('targetRef')
            if fid and s and tg:
                flows.append((fid, s, tg))
    return raw, proc.get('id'), nodes, order, flows


def layout(nodes, order, flows):
    # 边界事件出边透明化到宿主:让支线基于宿主层 +1,而非孤悬在第 0 层
    eff = []
    for fid, s, t in flows:
        if s in nodes and nodes[s]['type'] == 'boundaryEvent' and nodes[s]['attached']:
            s = nodes[s]['attached']
        eff.append((fid, s, t))

    main = [n for n in order if nodes[n]['type'] != 'boundaryEvent']
    layer = {n: 0 for n in main}
    # 最长路径分层(Bellman-Ford 松弛,容忍环)
    for _ in range(len(main) + 5):
        changed = False
        for _fid, s, t in eff:
            if s in layer and t in layer and layer[t] < layer[s] + 1:
                layer[t] = layer[s] + 1
                changed = True
        if not changed:
            break
    # 边界事件跟随宿主层
    for n in order:
        if nodes[n]['type'] == 'boundaryEvent':
            layer[n] = layer.get(nodes[n]['attached'], 0)

    # 层内垂直居中堆叠(边界事件不占常规行,稍后贴宿主)
    bylayer = defaultdict(list)
    for n in main:
        bylayer[layer[n]].append(n)
    pos = {}
    for L, ns in bylayer.items():
        cx = X0 + L * COL_W
        k = len(ns)
        for i, n in enumerate(ns):
            pos[n] = (cx, CY + (i - (k - 1) / 2) * ROW_H)
    # 边界事件:贴宿主下边缘、略偏右
    for n in order:
        if nodes[n]['type'] == 'boundaryEvent':
            hx, hy = pos.get(nodes[n]['attached'], (X0, CY))
            hw, hh = size_of(nodes[nodes[n]['attached']]['type']) if nodes[n]['attached'] in nodes else (110, 70)
            pos[n] = (hx + hw * 0.30, hy + hh / 2)
    return pos, layer


def anchors(sp, ss, tp, ts):
    (sx, sy), (sw, sh) = sp, ss
    (tx, ty), (tw, th) = tp, ts
    dx, dy = tx - sx, ty - sy
    if abs(dx) >= abs(dy):
        if dx >= 0:
            return (sx + sw / 2, sy), (tx - tw / 2, ty)
        return (sx - sw / 2, sy), (tx + tw / 2, ty)
    if dy >= 0:
        return (sx, sy + sh / 2), (tx, ty - th / 2)
    return (sx, sy - sh / 2), (tx, ty + th / 2)


def gen_di(proc_id, nodes, order, flows, pos):
    sz = {n: size_of(nodes[n]['type']) for n in nodes}
    out = [f'  <bpmndi:BPMNDiagram id="BPMNDiagram_{proc_id}">',
           f'    <bpmndi:BPMNPlane id="BPMNPlane_{proc_id}" bpmnElement="{proc_id}">']
    for n in order:
        cx, cy = pos[n]
        w, h = sz[n]
        out.append(f'      <bpmndi:BPMNShape id="Shape_{n}" bpmnElement="{n}">')
        out.append(f'        <omgdc:Bounds x="{round(cx - w / 2)}" y="{round(cy - h / 2)}" width="{w}" height="{h}"/>')
        out.append('      </bpmndi:BPMNShape>')
    for fid, s, t in flows:
        if s not in pos or t not in pos:
            continue
        (x1, y1), (x2, y2) = anchors(pos[s], sz[s], pos[t], sz[t])
        out.append(f'      <bpmndi:BPMNEdge id="Edge_{fid}" bpmnElement="{fid}">')
        out.append(f'        <omgdi:waypoint x="{round(x1)}" y="{round(y1)}"/>')
        out.append(f'        <omgdi:waypoint x="{round(x2)}" y="{round(y2)}"/>')
        out.append('      </bpmndi:BPMNEdge>')
    out.append('    </bpmndi:BPMNPlane>')
    out.append('  </bpmndi:BPMNDiagram>')
    return '\n'.join(out)


def inject(raw, di_xml):
    m = re.search(r'<(?:\w+:)?definitions\b[^>]*>', raw, re.DOTALL)
    head = m.group(0)
    add = ''
    if 'xmlns:bpmndi' not in head:
        add += f' xmlns:bpmndi="{DI_NS}"'
    if 'xmlns:omgdc' not in head:
        add += f' xmlns:omgdc="{DC_NS}"'
    if 'xmlns:omgdi' not in head:
        add += f' xmlns:omgdi="{DDI_NS}"'
    new_head = head[:-1] + add + '>' if add else head
    raw = raw[:m.start()] + new_head + raw[m.end():]
    # 在最后一个 </definitions> 前插入 DI 块
    cm = list(re.finditer(r'</(?:\w+:)?definitions>', raw))[-1]
    return raw[:cm.start()] + di_xml + '\n' + raw[cm.start():]


def has_di(raw):
    return 'BPMNDiagram' in raw


def dry_run(path):
    raw, pid, nodes, order, flows = parse_proc(path)
    pos, layer = layout(nodes, order, flows)
    print(f'\n=== {path}  process={pid}  节点={len(nodes)} 边={len(flows)} 已含DI={has_di(raw)} ===')
    for n in sorted(order, key=lambda x: (layer[x], pos[x][1])):
        cx, cy = pos[n]
        print(f'  L{layer[n]:<2} ({cx:6.0f},{cy:6.0f}) {nodes[n]["type"]:<16} {n:<24} {nodes[n]["name"]}')
    # 重叠检测
    seen = {}
    for n in order:
        key = (round(pos[n][0]), round(pos[n][1]))
        if key in seen:
            print(f'  ⚠ 坐标重叠: {n} 与 {seen[key]} 同在 {key}')
        seen[key] = n


def write_file(path, force=False):
    raw, pid, nodes, order, flows = parse_proc(path)
    if has_di(raw) and not force:
        print(f'  跳过(已含 DI): {path}')
        return
    pos, _ = layout(nodes, order, flows)
    di = gen_di(pid, nodes, order, flows, pos)
    new = inject(raw, di)
    open(path, 'w', encoding='utf-8').write(new)
    print(f'  ✓ 已注入 DI: {path}  (Shape={len(order)} Edge={len(flows)})')


def check_file(path):
    raw, pid, nodes, order, flows = parse_proc(path)
    flow_ids = {f[0] for f in flows}
    shapes = re.findall(r'BPMNShape[^>]*bpmnElement="([^"]+)"', raw)
    edges = re.findall(r'BPMNEdge[^>]*bpmnElement="([^"]+)"', raw)
    ok = True
    miss_shape = [n for n in order if n not in shapes]
    miss_edge = [f for f in flow_ids if f not in edges]
    bad_shape = [s for s in shapes if s not in nodes]
    bad_edge = [e for e in edges if e not in flow_ids]
    if miss_shape:
        ok = False; print(f'  ✗ {path}: {len(miss_shape)} 个节点缺 Shape: {miss_shape}')
    if miss_edge:
        ok = False; print(f'  ✗ {path}: {len(miss_edge)} 条边缺 Edge: {miss_edge}')
    if bad_shape:
        ok = False; print(f'  ✗ {path}: Shape 引用了不存在的节点: {bad_shape}')
    if bad_edge:
        ok = False; print(f'  ✗ {path}: Edge 引用了不存在的边: {bad_edge}')
    if ok:
        print(f'  ✓ {path}: DI 完整 (Shape {len(shapes)}/{len(order)}, Edge {len(edges)}/{len(flow_ids)})')
    return ok


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__); return
    mode = 'dry'
    force = False
    files = []
    for a in args:
        if a == '--write':
            mode = 'write'
        elif a == '--check':
            mode = 'check'
        elif a == '--force':
            force = True
        else:
            files.append(a)
    allok = True
    for f in files:
        if mode == 'dry':
            dry_run(f)
        elif mode == 'write':
            write_file(f, force)
        elif mode == 'check':
            allok = check_file(f) and allok
    if mode == 'check' and not allok:
        sys.exit(1)


if __name__ == '__main__':
    main()
