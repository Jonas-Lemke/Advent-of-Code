def get_input():
    file = open("input.txt", "r")
    puzzle_input = file.read()
    file.close()
    ids = [int(elem) for elem in puzzle_input.split()]
    return ids

def product_of_most_common_ids():
    ids = get_input()

    uniq_ids = sorted(set(ids))

    id_occ_dict = {}    
    for uniq_id in uniq_ids:
        occ = ids.count(uniq_id)        
        id_occ_dict[uniq_id] = occ

    ids_sorted_by_occ = sorted(id_occ_dict, key=id_occ_dict.get)
     
    return ids_sorted_by_occ[-3] * ids_sorted_by_occ[-2] * ids_sorted_by_occ[-1]  

print(product_of_most_common_ids())
