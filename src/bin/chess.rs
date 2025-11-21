use std::io::{self, Write};
use rand::seq::IteratorRandom;
use rand::thread_rng;

#[derive(Copy, Clone, PartialEq)]
enum Piece {
    WP, WN, WB, WR, WQ, WK,
    BP, BN, BB, BR, BQ, BK,
    Empty,
}

impl Piece {
    fn to_char(self) -> char {
        match self {
            Piece::WP => 'P', Piece::WN => 'N', Piece::WB => 'B', Piece::WR => 'R', Piece::WQ => 'Q', Piece::WK => 'K',
            Piece::BP => 'p', Piece::BN => 'n', Piece::BB => 'b', Piece::BR => 'r', Piece::BQ => 'q', Piece::BK => 'k',
            Piece::Empty => '.',
        }
    }
}

struct Board {
    squares: [[Piece; 8]; 8],
}

impl Board {
    fn new() -> Self {
        use Piece::*;
        let mut squares = [[Empty;8];8];

        // Pawns
        for i in 0..8 { squares[1][i] = WP; squares[6][i] = BP; }
        // Rooks
        squares[0][0] = WR; squares[0][7] = WR;
        squares[7][0] = BR; squares[7][7] = BR;
        // Knights
        squares[0][1] = WN; squares[0][6] = WN;
        squares[7][1] = BN; squares[7][6] = BN;
        // Bishops
        squares[0][2] = WB; squares[0][5] = WB;
        squares[7][2] = BB; squares[7][5] = BB;
        // Queens
        squares[0][3] = WQ; squares[7][3] = BQ;
        // Kings
        squares[0][4] = WK; squares[7][4] = BK;

        // Note: board index [rank][file] where rank 0 is White's back rank (rank 1)
        Self { squares }
    }

    fn print(&self) {
        println!("  a b c d e f g h");
        for rank in (0..8).rev() {
            print!("{} ", rank+1);
            for file in 0..8 {
                print!("{} ", self.squares[rank][file].to_char());
            }
            println!();
        }
    }

    fn apply_move(&mut self, mv: &str) -> Result<(), String> {
        // expect moves like e2e4 or e7e8q
        if mv.len() < 4 { return Err("move too short".into()); }
        let bytes = mv.as_bytes();

        let file_from = (bytes[0] as char) as u8;
        let rank_from = (bytes[1] as char) as u8;
        let file_to = (bytes[2] as char) as u8;
        let rank_to = (bytes[3] as char) as u8;

        if !(b'a'..=b'h').contains(&file_from) || !(b'1'..=b'8').contains(&rank_from) ||
           !(b'a'..=b'h').contains(&file_to) || !(b'1'..=b'8').contains(&rank_to) {
            return Err("invalid coordinates".into());
        }

        let from_file = (file_from - b'a') as usize;
        let from_rank = (rank_from - b'1') as usize;
        let to_file = (file_to - b'a') as usize;
        let to_rank = (rank_to - b'1') as usize;

        let piece = self.squares[from_rank][from_file];
        if piece == Piece::Empty { return Err("no piece at source".into()); }

        // validate move for the piece
        if !self.is_move_legal(piece, from_rank, from_file, to_rank, to_file) {
            return Err("illegal move for piece".into());
        }

        // perform move, handle promotion for pawns reaching last rank
        self.squares[to_rank][to_file] = piece;
        self.squares[from_rank][from_file] = Piece::Empty;

        // simple auto-promotion to queen if pawn reaches last rank
        use Piece::*;
        if piece == WP && to_rank == 7 {
            self.squares[to_rank][to_file] = WQ;
        }
        if piece == BP && to_rank == 0 {
            self.squares[to_rank][to_file] = BQ;
        }

        Ok(())
    }

    fn is_white_piece(p: Piece) -> bool {
        matches!(p, Piece::WP|Piece::WN|Piece::WB|Piece::WR|Piece::WQ|Piece::WK)
    }

    fn is_black_piece(p: Piece) -> bool {
        matches!(p, Piece::BP|Piece::BN|Piece::BB|Piece::BR|Piece::BQ|Piece::BK)
    }

    fn is_move_legal(&self, piece: Piece, fr: usize, ff: usize, tr: usize, tf: usize) -> bool {
        use Piece::*;
        // can't capture own piece
        let dst = self.squares[tr][tf];
        if dst != Piece::Empty {
            if Board::is_white_piece(piece) && Board::is_white_piece(dst) { return false; }
            if Board::is_black_piece(piece) && Board::is_black_piece(dst) { return false; }
        }

        match piece {
            WP => {
                // white pawn moves up (increasing rank)
                if ff == tf {
                    // single step
                    if tr == fr + 1 && self.squares[tr][tf] == Piece::Empty { return true; }
                    // double step from rank 1
                    if fr == 1 && tr == fr + 2 && self.squares[fr+1][ff] == Piece::Empty && self.squares[tr][tf] == Piece::Empty { return true; }
                } else if (ff as isize - tf as isize).abs() == 1 && tr == fr + 1 {
                    // capture
                    if Board::is_black_piece(self.squares[tr][tf]) { return true; }
                }
                false
            }
            BP => {
                // black pawns move down (decreasing rank)
                if ff == tf {
                    if tr + 1 == fr && self.squares[tr][tf] == Piece::Empty { return true; }
                    if fr == 6 && tr + 2 == fr && self.squares[fr-1][ff] == Piece::Empty && self.squares[tr][tf] == Piece::Empty { return true; }
                } else if (ff as isize - tf as isize).abs() == 1 && tr + 1 == fr {
                    if Board::is_white_piece(self.squares[tr][tf]) { return true; }
                }
                false
            }
            WN | BN => {
                let dr = (fr as isize - tr as isize).abs();
                let df = (ff as isize - tf as isize).abs();
                (dr == 2 && df == 1) || (dr == 1 && df == 2)
            }
            WB | BB => {
                let dr = (fr as isize - tr as isize);
                let df = (ff as isize - tf as isize);
                if dr.abs() != df.abs() { return false; }
                self.is_path_clear(fr, ff, tr, tf)
            }
            WR | BR => {
                if fr != tr && ff != tf { return false; }
                self.is_path_clear(fr, ff, tr, tf)
            }
            WQ | BQ => {
                let dr = (fr as isize - tr as isize).abs();
                let df = (ff as isize - tf as isize).abs();
                if dr == 0 || df == 0 || dr == df { return self.is_path_clear(fr, ff, tr, tf); }
                false
            }
            WK | BK => {
                let dr = (fr as isize - tr as isize).abs();
                let df = (ff as isize - tf as isize).abs();
                (dr <= 1 && df <= 1)
            }
            Empty => false,
        }
    }

    fn is_path_clear(&self, fr: usize, ff: usize, tr: usize, tf: usize) -> bool {
        let dr = tr as isize - fr as isize;
        let df = tf as isize - ff as isize;
        let step_r = dr.signum();
        let step_f = df.signum();
        let mut r = fr as isize + step_r;
        let mut f = ff as isize + step_f;
        while r != tr as isize || f != tf as isize {
            if self.squares[r as usize][f as usize] != Piece::Empty { return false; }
            r += step_r; f += step_f;
        }
        true
    }

    fn make_move_clone(&self, fr: usize, ff: usize, tr: usize, tf: usize) -> Self {
        let mut nb = Board { squares: self.squares };
        let piece = nb.squares[fr][ff];
        nb.squares[tr][tf] = piece;
        nb.squares[fr][ff] = Piece::Empty;
        // auto-promotion like in apply_move
        use Piece::*;
        if piece == WP && tr == 7 { nb.squares[tr][tf] = WQ; }
        if piece == BP && tr == 0 { nb.squares[tr][tf] = BQ; }
        nb
    }

    fn find_king(&self, color: &str) -> Option<(usize, usize)> {
        for r in 0..8 {
            for f in 0..8 {
                match (color, self.squares[r][f]) {
                    ("white", Piece::WK) => return Some((r,f)),
                    ("black", Piece::BK) => return Some((r,f)),
                    _ => {}
                }
            }
        }
        None
    }

    fn is_in_check(&self, color: &str) -> bool {
        // find king
        let king_pos = match self.find_king(color) {
            Some(p) => p,
            None => return false,
        };
        let (kr, kf) = king_pos;

        // any opponent piece that can legally move to king square -> check
        let opponent = if color == "white" { "black" } else { "white" };
        for r in 0..8 {
            for f in 0..8 {
                let p = self.squares[r][f];
                if p == Piece::Empty { continue; }
                if let Some(c) = Board::color_of(p) {
                    if c != opponent { continue; }
                } else { continue; }
                // use is_move_legal to test attack (destination is occupied by king which is allowed)
                if self.is_move_legal(p, r, f, kr, kf) {
                    return true;
                }
            }
        }
        false
    }

    fn color_of(piece: Piece) -> Option<&'static str> {
        use Piece::*;
        match piece {
            WP|WN|WB|WR|WQ|WK => Some("white"),
            BP|BN|BB|BR|BQ|BK => Some("black"),
            Empty => None,
        }
    }

    fn generate_pseudo_legal_moves(&self, color: &str) -> Vec<String> {
        let mut moves = Vec::new();
        for fr in 0..8 {
            for ff in 0..8 {
                let p = self.squares[fr][ff];
                if p == Piece::Empty { continue; }
                if let Some(c) = Board::color_of(p) {
                    if c != color { continue; }
                } else { continue; }

                for tr in 0..8 {
                    for tf in 0..8 {
                        if fr == tr && ff == tf { continue; }
                        if self.is_move_legal(p, fr, ff, tr, tf) {
                            // ensure move doesn't leave own king in check
                            let nb = self.make_move_clone(fr, ff, tr, tf);
                            if nb.is_in_check(color) { continue; }
                            let mv = format!("{}{}{}{}",
                                (b'a'+ff as u8) as char,
                                (b'1'+fr as u8) as char,
                                (b'a'+tf as u8) as char,
                                (b'1'+tr as u8) as char);
                            moves.push(mv);
                        }
                    }
                }
            }
        }
        moves
    }
}

fn main() {
    let mut board = Board::new();
    println!("Simple chess REPL. Enter moves like e2e4. Type 'quit' or 'exit' to leave.");
    board.print();

    let stdin = io::stdin();
    let mut turn = "white"; // white moves first (player)
    loop {
        if turn == "white" {
            print!("> ");
            io::stdout().flush().unwrap();
            let mut line = String::new();
            if stdin.read_line(&mut line).is_err() { break; }
            let line = line.trim();
            if line.is_empty() { continue; }
            if line == "quit" || line == "exit" { break; }

            match board.apply_move(line) {
                Ok(()) => { board.print(); turn = "black"; }
                Err(e) => println!("Error: {}", e),
            }
        } else {
            // AI (black) picks a random pseudo-legal move
            let moves = board.generate_pseudo_legal_moves("black");
            if moves.is_empty() {
                println!("Black has no moves. Game over.");
                break;
            }
            // If black is in check, filter moves that resolve check (should already be filtered), but prefer captures of checking piece or moving king
            let mut rng = thread_rng();
            let chosen = if board.is_in_check("black") {
                // try to find a move that results in no check (already ensured by generation), but prefer moves that capture or move king
                let mut priority: Vec<String> = Vec::new();
                for mv in &moves {
                    // simple heuristic: prefer moves that are captures (destination occupied before move)
                    let bytes = mv.as_bytes();
                    let tf = (bytes[2] - b'a') as usize;
                    let tr = (bytes[3] - b'1') as usize;
                    if Board::color_of(board.squares[tr][tf]).is_some() {
                        priority.push(mv.clone());
                    }
                }
                if !priority.is_empty() { priority.into_iter().choose(&mut rng) }
                else { moves.into_iter().choose(&mut rng) }
            } else {
                moves.into_iter().choose(&mut rng)
            };
            if let Some(chosen) = chosen {
                println!("AI plays: {}", chosen);
                let _ = board.apply_move(&chosen);
                board.print();
            }
            turn = "white";
        }
    }

    println!("Goodbye");
}
