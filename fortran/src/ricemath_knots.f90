!> Exact knot and braid functions. Each routine calls the C library of ricemath-knots.
!>
!> Every routine ends with `status` (0 on success) and an optional `detail`.
!> A status other than 0 is `kind + 256 * (position + 1)`; use `rm_error_kind`
!> to get the kind. A routine never stops the program on bad input.
module ricemath_knots
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: RM_OK = 0, RM_INVALID_INPUT = 1, RM_NO_VALUE = 2
  integer, parameter, public :: RM_NULL_POINTER = 3, RM_PANIC = 4, RM_UNKNOWN_ERROR = 5
  integer, parameter, public :: RM_MAX_CROSSINGS = 64, RM_MAX_LETTERS = 64
  integer, parameter, public :: RM_MAX_STRANDS = 16, RM_LAURENT_TERMS = 128
  integer, parameter, public :: RM_POLY2_V_MIN = -32, RM_POLY2_Z_MIN = -12
  integer, parameter :: WORKSPACE_WORDS = 33280

  !> A PD code. `crossings(:, k)` is crossing k, labels 1 to 2n. `signs` is output only.
  type, public :: rm_pd
    integer :: count = 0
    integer :: crossings(4, 64) = 0
    integer :: signs(64) = 0
  end type rm_pd

  !> A braid word. `letters(k)` is nonzero with absolute value below `strands`.
  type, public :: rm_braid
    integer :: strands = 0
    integer :: len = 0
    integer :: letters(64) = 0
  end type rm_braid

  !> A Laurent polynomial: `coeffs(k)` is the coefficient of t^(low + k - 1), k = 1 to len.
  type, bind(c), public :: rm_laurent
    integer(c_int32_t) :: low = 0
    integer(c_int32_t) :: len = 0
    integer(c_int64_t) :: coeffs(128) = 0
  end type rm_laurent

  !> A polynomial in v and z: `coeffs(b - RM_POLY2_Z_MIN + 1, a - RM_POLY2_V_MIN + 1)` is v^a z^b.
  type, bind(c), public :: rm_poly2
    integer(c_int64_t) :: coeffs(32, 64) = 0
  end type rm_poly2

  !> Facts about an error. Text fields end with a NUL; use `rm_detail_text`.
  type, bind(c), public :: rm_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_detail

  type, bind(c) :: c_pd
    integer(c_int32_t) :: count
    integer(c_int8_t) :: crossings(4, 64)
    integer(c_int8_t) :: signs(64)
  end type c_pd

  type, bind(c) :: c_braid
    integer(c_int32_t) :: strands
    integer(c_int32_t) :: len
    integer(c_int8_t) :: letters(64)
  end type c_braid

  interface
    function c_error_kind(code) bind(c, name="rm_knots_error_kind")
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: c_error_kind
    end function
    function c_error_kind_name(code) bind(c, name="rm_knots_error_kind_name")
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: c_error_kind_name
    end function
    function c_version() bind(c, name="rm_knots_version")
      import :: c_ptr
      type(c_ptr) :: c_version
    end function
    function c_strlen(s) bind(c, name="strlen")
      import :: c_ptr, c_size_t
      type(c_ptr), value :: s
      integer(c_size_t) :: c_strlen
    end function

    function c_pd_laurent(pd, out, detail) result(r)
      import :: c_pd, rm_laurent, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      type(rm_laurent), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_pd_i32(pd, out, detail) result(r)
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_pd_size(pd, out, detail) result(r)
      import :: c_pd, c_int32_t, c_size_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_pd_u64(pd, out, detail) result(r)
      import :: c_pd, c_int32_t, c_int64_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int64_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_pd_pd(pd, out, detail) result(r)
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      type(c_pd), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_pd_n_lohi(pd, n, lo, hi, detail) result(r)
      import :: c_pd, c_int32_t, c_int64_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: lo, hi
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_pd_n_i32(pd, n, out, detail) result(r)
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_pd_poly2(pd, out, detail) result(r)
      import :: c_pd, rm_poly2, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      type(rm_poly2), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_braid_i32(b, out, detail) result(r)
      import :: c_braid, c_int32_t, c_ptr
      type(c_braid), intent(in) :: b
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_braid2_i32(a, b, out, detail) result(r)
      import :: c_braid, c_int32_t, c_ptr
      type(c_braid), intent(in) :: a, b
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_braid_braid(b, out, detail) result(r)
      import :: c_braid, c_int32_t, c_ptr
      type(c_braid), intent(in) :: b
      type(c_braid), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_braid_pd(b, out, detail) result(r)
      import :: c_braid, c_pd, c_int32_t, c_ptr
      type(c_braid), intent(in) :: b
      type(c_pd), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
  end interface

  interface
    function c_linking_number(pd, i, j, out, detail) result(r) bind(c, name="rm_knots_linking_number")
      import :: c_pd, c_int32_t, c_size_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_size_t), value :: i, j
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_remove_kinks(pd, out, circles, detail) result(r) bind(c, name="rm_knots_remove_kinks")
      import :: c_pd, c_int32_t, c_size_t, c_ptr
      type(c_pd), intent(in) :: pd
      type(c_pd), intent(out) :: out
      integer(c_size_t), intent(out) :: circles
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_burau(b, workspace, capacity, out, written, detail) result(r) &
        bind(c, name="rm_knots_burau_matrix")
      import :: c_braid, rm_laurent, c_int32_t, c_int64_t, c_size_t, c_ptr
      type(c_braid), intent(in) :: b
      integer(c_int64_t), intent(inout) :: workspace(*)
      integer(c_size_t), value :: capacity
      type(rm_laurent), intent(inout) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
  end interface

  ! One C entry point per name. The bind(c) names are bound below by wrapper functions.
  interface
    function f_alexander(pd, out, detail) result(r) bind(c, name="rm_knots_alexander_polynomial")
      import :: c_pd, rm_laurent, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      type(rm_laurent), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_conway(pd, out, detail) result(r) bind(c, name="rm_knots_conway_polynomial")
      import :: c_pd, rm_laurent, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      type(rm_laurent), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_bracket(pd, out, detail) result(r) bind(c, name="rm_knots_kauffman_bracket")
      import :: c_pd, rm_laurent, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      type(rm_laurent), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_jones(pd, out, detail) result(r) bind(c, name="rm_knots_jones_polynomial")
      import :: c_pd, rm_laurent, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      type(rm_laurent), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_determinant(pd, out, detail) result(r) bind(c, name="rm_knots_knot_determinant")
      import :: c_pd, c_int32_t, c_int64_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int64_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_tricolorable(pd, out, detail) result(r) bind(c, name="rm_knots_is_tricolorable")
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_alternating(pd, out, detail) result(r) bind(c, name="rm_knots_is_alternating")
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_plus_adequate(pd, out, detail) result(r) bind(c, name="rm_knots_is_plus_adequate")
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_minus_adequate(pd, out, detail) result(r) bind(c, name="rm_knots_is_minus_adequate")
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_writhe(pd, out, detail) result(r) bind(c, name="rm_knots_writhe")
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_arf(pd, out, detail) result(r) bind(c, name="rm_knots_arf_invariant")
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_components(pd, out, detail) result(r) bind(c, name="rm_knots_component_count")
      import :: c_pd, c_int32_t, c_size_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_seifert(pd, out, detail) result(r) bind(c, name="rm_knots_seifert_circle_count")
      import :: c_pd, c_int32_t, c_size_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_all_a(pd, out, detail) result(r) bind(c, name="rm_knots_all_a_state_circles")
      import :: c_pd, c_int32_t, c_size_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_all_b(pd, out, detail) result(r) bind(c, name="rm_knots_all_b_state_circles")
      import :: c_pd, c_int32_t, c_size_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_braid_index(pd, out, detail) result(r) bind(c, name="rm_knots_braid_index_lower_bound")
      import :: c_pd, c_int32_t, c_size_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_kinks(pd, out, detail) result(r) bind(c, name="rm_knots_kink_count")
      import :: c_pd, c_int32_t, c_size_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_mirror(pd, out, detail) result(r) bind(c, name="rm_knots_mirror")
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      type(c_pd), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_homfly(pd, out, detail) result(r) bind(c, name="rm_knots_homfly_polynomial")
      import :: c_pd, rm_poly2, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      type(rm_poly2), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_fox(pd, n, lo, hi, detail) result(r) bind(c, name="rm_knots_fox_coloring_count")
      import :: c_pd, c_int32_t, c_int64_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: lo, hi
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_fox_mod(pd, n, lo, hi, detail) result(r) bind(c, name="rm_knots_fox_coloring_count_mod")
      import :: c_pd, c_int32_t, c_int64_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: lo, hi
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_fox_colorable(pd, n, out, detail) result(r) bind(c, name="rm_knots_is_fox_colorable")
      import :: c_pd, c_int32_t, c_ptr
      type(c_pd), intent(in) :: pd
      integer(c_int32_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_exponent_sum(b, out, detail) result(r) bind(c, name="rm_knots_exponent_sum")
      import :: c_braid, c_int32_t, c_ptr
      type(c_braid), intent(in) :: b
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_trivial(b, out, detail) result(r) bind(c, name="rm_knots_is_trivial_braid")
      import :: c_braid, c_int32_t, c_ptr
      type(c_braid), intent(in) :: b
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_equal(a, b, out, detail) result(r) bind(c, name="rm_knots_braids_equal")
      import :: c_braid, c_int32_t, c_ptr
      type(c_braid), intent(in) :: a, b
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_compare(a, b, out, detail) result(r) bind(c, name="rm_knots_sigma_compare")
      import :: c_braid, c_int32_t, c_ptr
      type(c_braid), intent(in) :: a, b
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_reduce(b, out, detail) result(r) bind(c, name="rm_knots_handle_reduce")
      import :: c_braid, c_int32_t, c_ptr
      type(c_braid), intent(in) :: b
      type(c_braid), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function f_closure(b, out, detail) result(r) bind(c, name="rm_knots_braid_closure")
      import :: c_braid, c_pd, c_int32_t, c_ptr
      type(c_braid), intent(in) :: b
      type(c_pd), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
  end interface

  public :: rm_error_kind, rm_error_kind_name, rm_version, rm_detail_text
  public :: rm_alexander_polynomial, rm_conway_polynomial, rm_kauffman_bracket
  public :: rm_jones_polynomial, rm_homfly_polynomial, rm_knot_determinant
  public :: rm_is_tricolorable, rm_is_alternating, rm_is_plus_adequate, rm_is_minus_adequate
  public :: rm_writhe, rm_arf_invariant, rm_component_count, rm_seifert_circle_count
  public :: rm_all_a_state_circles, rm_all_b_state_circles, rm_braid_index_lower_bound
  public :: rm_kink_count, rm_linking_number, rm_mirror, rm_remove_kinks
  public :: rm_fox_coloring_count, rm_fox_coloring_count_mod, rm_is_fox_colorable
  public :: rm_braid_closure, rm_exponent_sum, rm_handle_reduce, rm_is_trivial_braid
  public :: rm_braids_equal, rm_sigma_compare, rm_burau_matrix

contains

  !> The kind of a status: 0 ok, 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic, 5 unknown_error.
  integer function rm_error_kind(status)
    integer, intent(in) :: status
    rm_error_kind = int(c_error_kind(int(status, c_int32_t)))
  end function rm_error_kind

  !> The name of the kind of a status.
  function rm_error_kind_name(status) result(name)
    integer, intent(in) :: status
    character(len=:), allocatable :: name
    name = c_text(c_error_kind_name(int(status, c_int32_t)))
  end function rm_error_kind_name

  !> The version of the C library.
  function rm_version() result(text)
    character(len=:), allocatable :: text
    text = c_text(c_version())
  end function rm_version

  !> The text of a NUL-ended field of a detail (`d%field` or `d%reason`).
  function rm_detail_text(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: n
    n = 0
    do while (n < size(chars))
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    text = transfer(chars(1:n), text)
  end function rm_detail_text

  function c_text(p) result(text)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(p)) then
      text = ""
      return
    end if
    n = int(c_strlen(p))
    call c_f_pointer(p, chars, [n])
    text = rm_detail_text(chars)
  end function c_text

  ! ---- conversion ----

  logical function to_c_pd(pd, c)
    type(rm_pd), intent(in) :: pd
    type(c_pd), intent(out) :: c
    integer :: k, m
    c%crossings = 0_c_int8_t
    c%signs = 0_c_int8_t
    c%count = int(pd%count, c_int32_t)
    to_c_pd = pd%count >= 0 .and. pd%count <= 64
    if (.not. to_c_pd) return
    do k = 1, pd%count
      do m = 1, 4
        ! No good label is above 128. A label outside 1 to 128 stays 0, which the C library rejects;
        ! 128 wraps to the same bits as the unsigned byte.
        if (pd%crossings(m, k) >= 1 .and. pd%crossings(m, k) <= 128) &
          c%crossings(m, k) = int(pd%crossings(m, k), c_int8_t)
      end do
    end do
  end function to_c_pd

  subroutine from_c_pd(c, pd)
    type(c_pd), intent(in) :: c
    type(rm_pd), intent(out) :: pd
    integer :: k, m
    pd%count = int(c%count)
    do k = 1, min(max(pd%count, 0), 64)
      do m = 1, 4
        pd%crossings(m, k) = iand(int(c%crossings(m, k)), 255)
      end do
      pd%signs(k) = int(c%signs(k))
    end do
  end subroutine from_c_pd

  logical function to_c_braid(b, c)
    type(rm_braid), intent(in) :: b
    type(c_braid), intent(out) :: c
    c%letters = 0_c_int8_t
    c%strands = int(b%strands, c_int32_t)
    c%len = int(b%len, c_int32_t)
    to_c_braid = b%len >= 0 .and. b%len <= 64
    if (to_c_braid) c%letters(1:b%len) = int(max(-128, min(127, b%letters(1:b%len))), c_int8_t)
  end function to_c_braid

  subroutine from_c_braid(c, b)
    type(c_braid), intent(in) :: c
    type(rm_braid), intent(out) :: b
    b%strands = int(c%strands)
    b%len = int(c%len)
    if (b%len >= 0 .and. b%len <= 64) b%letters(1:b%len) = int(c%letters(1:b%len))
  end subroutine from_c_braid

  !> Status of an input that does not fit the fixed Fortran arrays.
  integer function rejected(position, detail, field)
    integer, intent(in) :: position
    type(rm_detail), intent(inout), optional :: detail
    character(len=*), intent(in) :: field
    integer :: k
    rejected = RM_INVALID_INPUT + 256 * (position + 1)
    if (present(detail)) then
      detail = rm_detail()
      detail%code = int(rejected, c_int32_t)
      do k = 1, min(len(field), 31)
        detail%field(k) = field(k:k)
      end do
    end if
  end function rejected

  function dptr(detail) result(p)
    type(rm_detail), intent(in), target, optional :: detail
    type(c_ptr) :: p
    if (present(detail)) then
      p = c_loc(detail)
    else
      p = c_null_ptr
    end if
  end function dptr

  ! ---- PD code to Laurent polynomial ----

  subroutine rm_alexander_polynomial(pd, out, status, detail)
    type(rm_pd), intent(in) :: pd
    type(rm_laurent), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_alexander(c, out, dptr(detail)))
    end if
  end subroutine rm_alexander_polynomial

  subroutine rm_conway_polynomial(pd, out, status, detail)
    type(rm_pd), intent(in) :: pd
    type(rm_laurent), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_conway(c, out, dptr(detail)))
    end if
  end subroutine rm_conway_polynomial

  subroutine rm_kauffman_bracket(pd, out, status, detail)
    type(rm_pd), intent(in) :: pd
    type(rm_laurent), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_bracket(c, out, dptr(detail)))
    end if
  end subroutine rm_kauffman_bracket

  subroutine rm_jones_polynomial(pd, out, status, detail)
    type(rm_pd), intent(in) :: pd
    type(rm_laurent), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_jones(c, out, dptr(detail)))
    end if
  end subroutine rm_jones_polynomial

  subroutine rm_homfly_polynomial(pd, out, status, detail)
    type(rm_pd), intent(in) :: pd
    type(rm_poly2), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_homfly(c, out, dptr(detail)))
    end if
  end subroutine rm_homfly_polynomial

  subroutine rm_knot_determinant(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer(c_int64_t), intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    value = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_determinant(c, value, dptr(detail)))
    end if
  end subroutine rm_knot_determinant

  ! ---- PD code to a logical ----

  subroutine rm_is_tricolorable(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    logical, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_tricolorable(c, v, dptr(detail)))
    end if
    value = v /= 0
  end subroutine rm_is_tricolorable

  subroutine rm_is_alternating(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    logical, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_alternating(c, v, dptr(detail)))
    end if
    value = v /= 0
  end subroutine rm_is_alternating

  subroutine rm_is_plus_adequate(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    logical, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_plus_adequate(c, v, dptr(detail)))
    end if
    value = v /= 0
  end subroutine rm_is_plus_adequate

  subroutine rm_is_minus_adequate(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    logical, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_minus_adequate(c, v, dptr(detail)))
    end if
    value = v /= 0
  end subroutine rm_is_minus_adequate

  ! ---- PD code to a whole number ----

  subroutine rm_writhe(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_writhe(c, v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_writhe

  subroutine rm_arf_invariant(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_arf(c, v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_arf_invariant

  subroutine rm_component_count(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_size_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_components(c, v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_component_count

  subroutine rm_seifert_circle_count(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_size_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_seifert(c, v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_seifert_circle_count

  subroutine rm_all_a_state_circles(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_size_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_all_a(c, v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_all_a_state_circles

  subroutine rm_all_b_state_circles(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_size_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_all_b(c, v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_all_b_state_circles

  subroutine rm_braid_index_lower_bound(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_size_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_braid_index(c, v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_braid_index_lower_bound

  subroutine rm_kink_count(pd, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_size_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_kinks(c, v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_kink_count

  !> Linking number of loops i and j, counted from 0.
  subroutine rm_linking_number(pd, i, j, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(in) :: i, j
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else if (i < 0) then
      status = rejected(1, detail, "i")
    else if (j < 0) then
      status = rejected(2, detail, "j")
    else
      status = int(c_linking_number(c, int(i, c_size_t), int(j, c_size_t), v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_linking_number

  ! ---- PD code to PD code ----

  subroutine rm_mirror(pd, out, status, detail)
    type(rm_pd), intent(in) :: pd
    type(rm_pd), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c, r
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_mirror(c, r, dptr(detail)))
      if (status == 0) call from_c_pd(r, out)
    end if
  end subroutine rm_mirror

  !> Remove the Reidemeister I kinks; `circles` counts the circles left out.
  subroutine rm_remove_kinks(pd, out, circles, status, detail)
    type(rm_pd), intent(in) :: pd
    type(rm_pd), intent(out) :: out
    integer, intent(out) :: circles
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c, r
    integer(c_size_t) :: k
    k = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(c_remove_kinks(c, r, k, dptr(detail)))
      if (status == 0) call from_c_pd(r, out)
    end if
    circles = int(k)
  end subroutine rm_remove_kinks

  ! ---- Fox colourings ----

  !> Colourings modulo the prime p (below 65536) as `hi * 2**64 + lo` (two 64-bit words).
  subroutine rm_fox_coloring_count(pd, p, lo, hi, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(in) :: p
    integer(c_int64_t), intent(out) :: lo, hi
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    lo = 0
    hi = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_fox(c, int(p, c_int32_t), lo, hi, dptr(detail)))
    end if
  end subroutine rm_fox_coloring_count

  !> Colourings modulo any n of at least 2, as two 64-bit words.
  subroutine rm_fox_coloring_count_mod(pd, n, lo, hi, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(in) :: n
    integer(c_int64_t), intent(out) :: lo, hi
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    lo = 0
    hi = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_fox_mod(c, int(n, c_int32_t), lo, hi, dptr(detail)))
    end if
  end subroutine rm_fox_coloring_count_mod

  subroutine rm_is_fox_colorable(pd, n, value, status, detail)
    type(rm_pd), intent(in) :: pd
    integer, intent(in) :: n
    logical, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_pd) :: c
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_pd(pd, c)) then
      status = rejected(0, detail, "pd")
    else
      status = int(f_fox_colorable(c, int(n, c_int32_t), v, dptr(detail)))
    end if
    value = v /= 0
  end subroutine rm_is_fox_colorable

  ! ---- braids ----

  subroutine rm_braid_closure(b, out, status, detail)
    type(rm_braid), intent(in) :: b
    type(rm_pd), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_braid) :: c
    type(c_pd) :: r
    if (.not. to_c_braid(b, c)) then
      status = rejected(0, detail, "b")
    else
      status = int(f_closure(c, r, dptr(detail)))
      if (status == 0) call from_c_pd(r, out)
    end if
  end subroutine rm_braid_closure

  subroutine rm_exponent_sum(b, value, status, detail)
    type(rm_braid), intent(in) :: b
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_braid) :: c
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_braid(b, c)) then
      status = rejected(0, detail, "b")
    else
      status = int(f_exponent_sum(c, v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_exponent_sum

  subroutine rm_handle_reduce(b, out, status, detail)
    type(rm_braid), intent(in) :: b
    type(rm_braid), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_braid) :: c, r
    if (.not. to_c_braid(b, c)) then
      status = rejected(0, detail, "b")
    else
      status = int(f_reduce(c, r, dptr(detail)))
      if (status == 0) call from_c_braid(r, out)
    end if
  end subroutine rm_handle_reduce

  subroutine rm_is_trivial_braid(b, value, status, detail)
    type(rm_braid), intent(in) :: b
    logical, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_braid) :: c
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_braid(b, c)) then
      status = rejected(0, detail, "b")
    else
      status = int(f_trivial(c, v, dptr(detail)))
    end if
    value = v /= 0
  end subroutine rm_is_trivial_braid

  subroutine rm_braids_equal(a, b, value, status, detail)
    type(rm_braid), intent(in) :: a, b
    logical, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_braid) :: ca, cb
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_braid(a, ca)) then
      status = rejected(0, detail, "a")
    else if (.not. to_c_braid(b, cb)) then
      status = rejected(1, detail, "b")
    else
      status = int(f_equal(ca, cb, v, dptr(detail)))
    end if
    value = v /= 0
  end subroutine rm_braids_equal

  !> Dehornoy order of two braids: -1, 0 or 1.
  subroutine rm_sigma_compare(a, b, value, status, detail)
    type(rm_braid), intent(in) :: a, b
    integer, intent(out) :: value
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_braid) :: ca, cb
    integer(c_int32_t) :: v
    v = 0
    if (.not. to_c_braid(a, ca)) then
      status = rejected(0, detail, "a")
    else if (.not. to_c_braid(b, cb)) then
      status = rejected(1, detail, "b")
    else
      status = int(f_compare(ca, cb, v, dptr(detail)))
    end if
    value = int(v)
  end subroutine rm_sigma_compare

  !> Burau matrix, row by row, in `out` (at least strands * strands entries).
  subroutine rm_burau_matrix(b, out, written, status, detail)
    type(rm_braid), intent(in) :: b
    type(rm_laurent), intent(inout) :: out(:)
    integer, intent(out) :: written
    integer, intent(out) :: status
    type(rm_detail), intent(inout), target, optional :: detail
    type(c_braid) :: c
    integer(c_int64_t), allocatable :: work(:)
    type(rm_laurent), allocatable :: tmp(:)
    integer(c_size_t) :: w
    w = 0
    if (.not. to_c_braid(b, c)) then
      status = rejected(0, detail, "b")
    else
      allocate (work(WORKSPACE_WORDS), tmp(max(1, size(out))))
      work = 0
      tmp = out
      status = int(c_burau(c, work, int(size(out), c_size_t), tmp, w, dptr(detail)))
      if (status == 0) out = tmp
    end if
    written = int(w)
  end subroutine rm_burau_matrix

end module ricemath_knots
