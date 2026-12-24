generic
package Ricemath_Knots.Dehornoy with SPARK_Mode => On is
   package Word_Results is new Results (Braid_Word);
   package Boolean_Results is new Results (Boolean);
   type Order is (Less, Equal, Greater);
   package Order_Results is new Results (Order);
   type Entry_Array is
     array (Natural range 0 .. Max_Strands * Max_Strands - 1) of Laurent_Poly;
   type Burau is record
      Strands : Natural := 0;
      Entries : Entry_Array;
   end record;
   package Burau_Results is new Results (Burau);
   --  Dimensionless. Reduced word of B by Dehornoy handle reduction, with the
   --  strands of B. NoValue if the work passes Max_Work_Letters letters or
   --  the result has more than Max_Letters letters.
   function Handle_Reduce (B : Braid_Word) return Word_Results.Result;
   --  True when the reduced word is empty. NoValue if the work is too long.
   function Is_Trivial_Braid (B : Braid_Word) return Boolean_Results.Result;
   --  True when A^-1 B reduces to the empty word. InvalidInput b when the
   --  strands differ. NoValue if the work is too long.
   function Braids_Equal (A, B : Braid_Word) return Boolean_Results.Result;
   --  Dehornoy order of A and B: Less when A < B. Same errors as Braids_Equal.
   function Sigma_Compare (A, B : Braid_Word) return Order_Results.Result;
   --  Unreduced Burau matrix over Laurent polynomials in t, row-major, with
   --  Strands**2 entries (index 0 .. Strands**2 - 1). Dimensionless.
   --  NoValue on term capacity or Integer_64 overflow. The Rust out-buffer
   --  error does not exist here: the result owns its storage.
   function Burau_Matrix (B : Braid_Word) return Burau_Results.Result;
   function Strand_Count (B : Braid_Word) return Natural;
   function Letter_Count (B : Braid_Word) return Natural;
   function Letter (B : Braid_Word; I : Natural) return Integer
   with Pre => I < Letter_Count (B);
end Ricemath_Knots.Dehornoy;
