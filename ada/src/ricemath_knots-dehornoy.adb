with Ricemath_Knots.Laurent_Ops;

package body Ricemath_Knots.Dehornoy
  with SPARK_Mode => On
is
   use Interfaces;
   package L is new Ricemath_Knots.Laurent_Ops;
   type Work is array (Natural range 0 .. Max_Work_Letters - 1) of Integer;
   function Strand_Count (B : Braid_Word) return Natural
   is (B.Strands);
   function Letter_Count (B : Braid_Word) return Natural
   is (B.Length);
   function Letter (B : Braid_Word; I : Natural) return Integer
   is (Integer (B.Letters (I)));
   --  Smallest K with a handle (J, K), or Found = False.
   procedure Find_Handle
     (W : Work; N : Natural; J, K : out Natural; Found : out Boolean);
   procedure Find_Handle
     (W : Work; N : Natural; J, K : out Natural; Found : out Boolean)
   is
      Near : Integer;
      I    : Natural;
   begin
      J := 0;
      K := 0;
      Found := False;
      for Kk in 0 .. N - 1 loop
         I := abs W (Kk);
         Near := -1;
         for P in reverse 0 .. Kk - 1 loop
            if abs W (P) = I or else abs W (P) + 1 = I then
               Near := P;
               exit;
            end if;
         end loop;
         if Near >= 0 and then W (Near) = -W (Kk) then
            J := Near;
            K := Kk;
            Found := True;
            return;
         end if;
      end loop;
   end Find_Handle;
   --  Reduce W (0 .. N - 1) in place. Ok is False when work passes the buffer.
   procedure Reduce (W : in out Work; N : in out Natural; Ok : out Boolean);
   procedure Reduce (W : in out Work; N : in out Natural; Ok : out Boolean) is
      S     : Work := [others => 0];
      J, K  : Natural;
      Found : Boolean;
      M     : Natural;
      I, E  : Integer;
      procedure Push (V : Integer);
      procedure Push (V : Integer) is
      begin
         if M >= Max_Work_Letters then
            Ok := False;
         else
            S (M) := V;
            M := M + 1;
         end if;
      end Push;
   begin
      Ok := True;
      loop
         Find_Handle (W, N, J, K, Found);
         exit when not Found;
         I := abs W (J);
         E := (if W (J) > 0 then 1 else -1);
         M := 0;
         for P in 0 .. J - 1 loop
            Push (W (P));
         end loop;
         for P in J + 1 .. K - 1 loop
            if abs W (P) = I + 1 then
               Push (-(E * (I + 1)));
               Push ((if W (P) > 0 then I else -I));
               Push (E * (I + 1));
            else
               Push (W (P));
            end if;
         end loop;
         for P in K + 1 .. N - 1 loop
            Push (W (P));
         end loop;
         if not Ok then
            return;
         end if;
         W (0 .. M - 1) := S (0 .. M - 1);
         N := M;
      end loop;
   end Reduce;
   --  Load X then Y into W.
   procedure Pair
     (X      : Braid_Word;
      Invert : Boolean;
      Y      : Braid_Word;
      W      : out Work;
      N      : out Natural);
   procedure Pair
     (X      : Braid_Word;
      Invert : Boolean;
      Y      : Braid_Word;
      W      : out Work;
      N      : out Natural) is
   begin
      W := [others => 0];
      N := 0;
      if Invert then
         for P in reverse 0 .. X.Length - 1 loop
            W (N) := -(Integer (X.Letters (P)));
            N := N + 1;
         end loop;
      else
         for P in 0 .. X.Length - 1 loop
            W (N) := Integer (X.Letters (P));
            N := N + 1;
         end loop;
      end if;
      for P in 0 .. Y.Length - 1 loop
         W (N) := Integer (Y.Letters (P));
         N := N + 1;
      end loop;
   end Pair;
   Too_Long    : constant String :=
     "the work word passes MAX_WORK_LETTERS letters";
   Empty       : constant Braid_Word := (others => <>);
   function Handle_Reduce (B : Braid_Word) return Word_Results.Result is
      W  : Work;
      N  : Natural;
      Ok : Boolean;
      R  : Braid_Word := Empty;
   begin
      Pair (B, False, Empty, W, N);
      Reduce (W, N, Ok);
      if not Ok then
         return Word_Results.Unavailable (Too_Long);
      end if;
      if N > Max_Letters then
         return
           Word_Results.Unavailable
             ("the reduced word has more than MAX_LETTERS letters");
      end if;
      R.Strands := B.Strands;
      R.Length := N;
      for P in 0 .. N - 1 loop
         R.Letters (P) := Integer_8 (W (P));
      end loop;
      return (True, No_Value, 0, 0, R);
   end Handle_Reduce;
   function Is_Trivial_Braid (B : Braid_Word) return Boolean_Results.Result is
      W  : Work;
      N  : Natural;
      Ok : Boolean;
   begin
      Pair (B, False, Empty, W, N);
      Reduce (W, N, Ok);
      if not Ok then
         return Boolean_Results.Unavailable (Too_Long);
      end if;
      return (True, No_Value, 0, 0, N = 0);
   end Is_Trivial_Braid;
   Bad_Strands : constant String := "must have the strands of a";
   function Braids_Equal (A, B : Braid_Word) return Boolean_Results.Result is
      W  : Work;
      N  : Natural;
      Ok : Boolean;
   begin
      if A.Strands /= B.Strands then
         return Boolean_Results.Invalid ("b", Bad_Strands);
      end if;
      Pair (A, True, B, W, N);
      Reduce (W, N, Ok);
      if not Ok then
         return Boolean_Results.Unavailable (Too_Long);
      end if;
      return (True, No_Value, 0, 0, N = 0);
   end Braids_Equal;
   function Sigma_Compare (A, B : Braid_Word) return Order_Results.Result is
      W    : Work;
      N    : Natural;
      Ok   : Boolean;
      Low  : Natural := Natural'Last;
      Sign : Integer := 0;
   begin
      if A.Strands /= B.Strands then
         return Order_Results.Invalid ("b", Bad_Strands);
      end if;
      Pair (A, True, B, W, N);
      Reduce (W, N, Ok);
      if not Ok then
         return Order_Results.Unavailable (Too_Long);
      end if;
      if N = 0 then
         return (True, No_Value, 0, 0, Equal);
      end if;
      for P in 0 .. N - 1 loop
         if abs W (P) < Low then
            Low := abs W (P);
            Sign := W (P);
         end if;
      end loop;
      --  The first letter of the smallest index decides; all share one sign.
      return (True, No_Value, 0, 0, (if Sign > 0 then Less else Greater));
   end Sigma_Compare;
   function Burau_Matrix (B : Braid_Word) return Burau_Results.Result is
      N                                    : constant Natural := B.Strands;
      M                                    : Burau;
      Ok                                   : Boolean := True;
      I                                    : Natural;
      Left, Right, Shifted, T1, T2, NL, NR : Laurent_Poly;
   begin
      M.Strands := N;
      for P in M.Entries'Range loop
         M.Entries (P) := L.Zero;
      end loop;
      for D in 0 .. N - 1 loop
         M.Entries (D * N + D) := L.One;
      end loop;
      for P in 0 .. B.Length - 1 loop
         I := abs Integer (B.Letters (P)) - 1;
         for Row in 0 .. N - 1 loop
            Left := M.Entries (Row * N + I);
            Right := M.Entries (Row * N + I + 1);
            if B.Letters (P) > 0 then
               L.Shifted (Left, 1, Shifted, Ok);
               L.Sub (Left, Shifted, T1, Ok);
               L.Add (T1, Right, NL, Ok);
               NR := Shifted;
            else
               L.Shifted (Right, -1, Shifted, Ok);
               NL := Shifted;
               L.Sub (Right, Shifted, T2, Ok);
               L.Add (Left, T2, NR, Ok);
            end if;
            if not Ok then
               return
                 Burau_Results.Unavailable
                   ("Burau term capacity or i64 overflow");
            end if;
            M.Entries (Row * N + I) := NL;
            M.Entries (Row * N + I + 1) := NR;
         end loop;
      end loop;
      return (True, No_Value, 0, 0, M);
   end Burau_Matrix;
end Ricemath_Knots.Dehornoy;
