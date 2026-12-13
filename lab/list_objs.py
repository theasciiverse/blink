import bpy, collections
by = collections.defaultdict(list)
for o in bpy.data.objects:
    col = o.users_collection[0].name if o.users_collection else '-'
    by[col].append(o.name)
for c, names in by.items():
    print(c, len(names), sorted(set(n.split('.')[0] for n in names))[:60])
