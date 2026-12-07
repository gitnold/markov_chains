import json
from pprint import pprint

def calculate_prob_pairs(states: set, data: list) -> dict:
    """Calculates probabilities for pairs"""
    initial_counts = {}
    matrix = {}
    for state in states:
        matrix[state] = {}
        initial_counts[state] = {}
        for inner_state in states:
            matrix[state][inner_state] = 0
            initial_counts[state][inner_state] = 0

    pprint(matrix)
    pprint(initial_counts)

    ## parse the state sequences.
    for index in range((len(data) - 1)):
        if (index + 1) == len(data):
            break
        curr_state = data[index]
        next_state = data[index + 1]

        initial_counts[curr_state][next_state] += 1

    ## test equality.
    with open("weather_counts.json") as orig_counts:
        orig = json.load(orig_counts)
        if initial_counts == orig:
            print("Counts match!!!")
    
    pprint(initial_counts)
    print("Calculating pair probabilities....")
    for state in states:
        row_totals = sum(initial_counts[state].values())
        for inner_state in states:
            matrix[state][inner_state] = round((initial_counts[state][inner_state] / row_totals), 4)

    print("Final matrix.....")
    pprint(matrix)

    return matrix


def matrix_multiply(matrix_a: list, matrix_b: list) -> list:
    """Multiplies two variable size matrices"""
    if not matrix_a or not matrix_b or not matrix_a[0] or not matrix_b[0]:
        return []

    rows_a = len(matrix_a)
    cols_a = len(matrix_a[0])
    rows_b = len(matrix_b)
    cols_b = len(matrix_b[0])

    for row in matrix_a:
        if len(row) != cols_a:
            return []
    for row in matrix_b:
        if len(row) != cols_b:
            return []

    if cols_a != rows_b:
        return []

    result = []
    for i in range(rows_a):
        row = []
        for j in range(cols_b):
            total = 0.0
            for k in range(cols_a):
                total += matrix_a[i][k] * matrix_b[k][j]
            row.append(total)
        result.append(row)

    return result


def matrix_operations(matrix: dict, pi_matrix: list) -> list:
    """Gets stationary states via successive matrix multiplication"""
    ## check whether dimensions match.
    stationary_states = []
    values = []
    for key in matrix.keys():
        values.append(list(matrix[key].values()))

    if not values or not values[0] or not pi_matrix:
        return []

    num_states = len(values)
    for row in values:
        if len(row) != num_states:
            return []

    is_1d = not isinstance(pi_matrix[0], list)
    if is_1d:
        if len(pi_matrix) != num_states:
            return []
        current_pi = [list(pi_matrix)]
    else:
        for row in pi_matrix:
            if not isinstance(row, list) or len(row) != num_states:
                return []
        current_pi = [list(row) for row in pi_matrix]

    pprint(values)

    max_iterations = 1000
    tolerance = 1e-5
    for _ in range(max_iterations):
        next_pi = matrix_multiply(current_pi, values)
        if not next_pi:
            return []

        converged = True
        for i in range(len(current_pi)):
            for j in range(len(current_pi[i])):
                if abs(next_pi[i][j] - current_pi[i][j]) >= tolerance:
                    converged = False
                    break
            if not converged:
                break

        current_pi = next_pi
        if converged:
            break

    if is_1d:
        stationary_states = current_pi[0]
    else:
        stationary_states = current_pi

    print("Stationary states.....")
    pprint(stationary_states)

    return stationary_states


def main():
    states = set()
    initial_probs = {}
    initial_counts = {}
    data = []
    with open("weather_sequence.json") as weather_data:
        data = json.load(weather_data)
        states = data

    for state in states:
        initial_counts[state] = 0.0

    for item in data:
        if item in initial_counts:
            initial_counts[item] += 1
        else:
            continue

    pprint(initial_counts)
    total_states = sum(initial_counts.values())
    print(f"Total States in file {len(data)} : Total States in dict {total_states}")
    print("Calculating initial probabilities........")
    for state in states:
        original = initial_counts[state]
        initial_probs[state] = original / total_states
    pprint(initial_probs)
    matrix_operations(calculate_prob_pairs(states, data), [0,1,0])
    



if __name__ == "__main__":
    main()
