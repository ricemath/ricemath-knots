generic
package Ricemath_Knots.Laurent_Ops with SPARK_Mode => On is
   --  Checked Laurent polynomial arithmetic shared by Dehornoy and Bracket.
   --  Ok is cleared when a result needs more than Laurent_Terms terms, a
   --  coefficient leaves Integer_64, or an exponent leaves Integer_32. A call
   --  with Ok already False does nothing. R must not alias A or B.
   function Zero return Laurent_Poly;
   function One return Laurent_Poly;
   --  Dimensionless. Stored lowest exponent, then coefficients up from it.
   type Coeff_Array is array (Natural range <>) of Interfaces.Integer_64;
   function Make (Low : Integer; C : Coeff_Array) return Laurent_Poly;
   --  Trailing and leading zeros are trimmed. Needs C'Length <= 128.
   procedure Shifted
     (P  : Laurent_Poly;
      By : Integer;
      R  : out Laurent_Poly;
      Ok : in out Boolean);
   procedure Add
     (A, B : Laurent_Poly; R : out Laurent_Poly; Ok : in out Boolean);
   procedure Sub
     (A, B : Laurent_Poly; R : out Laurent_Poly; Ok : in out Boolean);
   procedure Mul
     (A, B : Laurent_Poly; R : out Laurent_Poly; Ok : in out Boolean);
   procedure Scale
     (P  : Laurent_Poly;
      K  : Interfaces.Integer_64;
      R  : out Laurent_Poly;
      Ok : in out Boolean);
end Ricemath_Knots.Laurent_Ops;
