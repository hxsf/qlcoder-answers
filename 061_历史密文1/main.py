#!env python3
def crack_transposition(cipher, msg_col_dim):
    msg_ch_arr = ['-' for n in range(len(cipher))]
    msg_row_dim = (len(cipher) + (msg_col_dim - 1)) / msg_col_dim

    idx_step = msg_row_dim - 1
    start_change_idx = (len(cipher) % msg_col_dim + 1) * msg_row_dim - 1

    for idx in range(0, len(cipher)):
        final_index = idx
        if final_index >= start_change_idx:
            final_index += (final_index - start_change_idx + idx_step) / idx_step
        msg_row_idx = final_index % msg_row_dim
        msg_col_idx = final_index / msg_row_dim
        msg_idx = msg_row_idx * msg_col_dim + msg_col_idx
        msg_ch_arr[msg_idx] = cipher[idx]

    return ''.join(msg_ch_arr)
