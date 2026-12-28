"""Stage `dom`: the tree that lxml makes of the bytes of an HTML file."""
import json, sys
from lxml import etree, html


def lines(node, depth, out):
    if isinstance(node.tag, str):
        out.append([depth, node.tag, list(node.attrib.items()), node.text or "", node.tail or ""])
        for child in node:
            lines(child, depth + 1, out)
    else:
        out.append([depth, "!", node.text or "", node.tail or ""])


def main(path):
    sys.setrecursionlimit(5000)
    out = []
    try:
        root = html.document_fromstring(open(path, "rb").read(), parser=html.HTMLParser(recover=True, no_network=True, huge_tree=False))
        lines(root, 0, out)
    except (etree.ParserError, etree.XMLSyntaxError):
        out.append("nothing")
    for line in out:
        print(json.dumps(line, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
