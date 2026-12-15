generic
package Ricemath_Knots.Braids with SPARK_Mode => On is
   type Integer_Array is array (Integer range <>) of Integer;
   package Word_Results is new Results (Braid_Word);
   package Pd_Results is new Results (Pd_Code);
   --  Dimensionless Artin indices. InvalidInput: strands, then letters.
   function New_Braid
     (Strands : Integer; Letters : Integer_Array) return Word_Results.Result;
   --  Dimensionless PD tuples, flattened. InvalidInput: crossings.
   function New_Pd (Labels : Integer_Array) return Pd_Results.Result;
   --  Join final to initial strand edges and relabel along components.
   --  Dimensionless. InvalidInput b for an untouched strand position.
   function Braid_Closure (B : Braid_Word) return Pd_Results.Result;
   --  Positive minus negative letters; dimensionless, no errors.
   function Exponent_Sum (B : Braid_Word) return Integer;
   function Crossing_Count (Pd : Pd_Code) return Natural;
   function Component_Count (Pd : Pd_Code) return Positive;
   function Tuple (Pd : Pd_Code; X : Natural) return Integer_Array
   with Pre => X < Crossing_Count (Pd);
   function Get_Roles (Pd : Pd_Code; X : Natural) return Roles
   with Pre => X < Crossing_Count (Pd);
   type Smoothing is record
      Diagram : Pd_Code;
      Circles : Natural;
   end record;
   package Smooth_Results is new Results (Smoothing);
   --  Swap over and under; dimensionless. InvalidInput crossing if X >= n.
   function Switched (Pd : Pd_Code; X : Natural) return Pd_Results.Result;
   --  Join under-in to over-out and over-in to under-out, then relabel.
   --  Dimensionless; extra circles exclude the unknot when no crossings remain.
   --  InvalidInput crossing if X >= n. Internal role errors propagate.
   function Smoothed (Pd : Pd_Code; X : Natural) return Smooth_Results.Result;
end Ricemath_Knots.Braids;
