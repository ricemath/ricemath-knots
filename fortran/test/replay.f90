!> Replays the cases of tests/fixtures/exact.tsv through the Fortran binding.
!> Run from the fortran folder. The environment variable RICEMATH_KNOTS_FIXTURE
!> overrides the path of the file (default ../tests/fixtures/exact.tsv).
program replay
  use, intrinsic :: iso_fortran_env, only: int64, error_unit
  use ricemath_knots
  implicit none

  character(len=:), allocatable :: path
  character(len=200000) :: line
  character(len=:), allocatable :: f(:)
  integer :: unit, ios, nrows, nreplayed, nfail, flen, envlen
  integer :: tabs(7), k, n, p
  character(len=64) :: fname

  call get_environment_variable("RICEMATH_KNOTS_FIXTURE", length=envlen)
  if (envlen > 0) then
    allocate (character(len=envlen) :: path)
    call get_environment_variable("RICEMATH_KNOTS_FIXTURE", path)
  else
    path = "../tests/fixtures/exact.tsv"
  end if
  open (newunit=unit, file=path, status="old", action="read", iostat=ios)
  if (ios /= 0) then
    write (error_unit, '(2A)') "cannot open ", path
    error stop 2
  end if
  nrows = 0
  nreplayed = 0
  nfail = 0
  do
    read (unit, '(A)', iostat=ios) line
    if (ios /= 0) exit
    flen = len_trim(line)
    if (flen == 0 .or. line(1:1) == "#" .or. line(1:8) == "function") cycle
    n = 0
    do k = 1, flen
      if (line(k:k) == char(9)) then
        n = n + 1
        if (n <= 7) tabs(n) = k
      end if
    end do
    if (n < 7) cycle
    nrows = nrows + 1
    fname = line(1:tabs(1) - 1)
    p = tabs(1)
    call run_row(trim(fname), line(tabs(2) + 1:tabs(3) - 1), line(tabs(3) + 1:tabs(4) - 1), &
                 line(tabs(4) + 1:tabs(5) - 1), line(tabs(5) + 1:tabs(6) - 1), &
                 line(tabs(6) + 1:tabs(7) - 1), nreplayed, nfail, line(tabs(1) + 1:tabs(2) - 1))
  end do
  close (unit)
  write (*, '(A,I0,A,I0,A,I0,A)') "replay: ", nrows, " rows, ", nreplayed, " replayed, ", nfail, " failed"
  if (nfail > 0 .or. nreplayed < 1000) error stop 1

contains

  !> Split text at the separator into integers. "-" or empty gives none.
  subroutine ints(text, sep, v, n)
    character(len=*), intent(in) :: text
    character, intent(in) :: sep
    integer(int64), intent(out) :: v(:)
    integer, intent(out) :: n
    integer :: i, start
    logical :: at_end
    n = 0
    if (text == "-" .or. len(text) == 0) return
    start = 1
    do i = 1, len(text) + 1
      at_end = i > len(text)
      if (.not. at_end) at_end = text(i:i) == sep
      if (at_end) then
        n = n + 1
        read (text(start:i - 1), *) v(n)
        start = i + 1
      end if
    end do
  end subroutine ints

  subroutine parse_pd(text, pd)
    character(len=*), intent(in) :: text
    type(rm_pd), intent(out) :: pd
    integer(int64) :: v(4000)
    integer(int64) :: q(4)
    integer :: i, start, m, j, nn
    logical :: at_end
    pd%count = 0
    if (text == "-") return
    start = 1
    do i = 1, len(text) + 1
      at_end = i > len(text)
      if (.not. at_end) at_end = text(i:i) == ";"
      if (at_end) then
        call ints(text(start:i - 1), ",", q, nn)
        pd%count = pd%count + 1
        if (pd%count <= 64) pd%crossings(:, pd%count) = int(q(1:4))
        start = i + 1
      end if
    end do
    m = 0
    j = 0
    v = 0
    if (m + j < 0) pd%count = 0
  end subroutine parse_pd

  subroutine parse_braid(text, b)
    character(len=*), intent(in) :: text
    type(rm_braid), intent(out) :: b
    integer(int64) :: v(4000)
    integer :: colon, nn
    b%strands = 0
    b%len = 0
    colon = index(text, ":")
    if (colon == 0) return
    read (text(1:colon - 1), *) b%strands
    call ints(text(colon + 1:), ",", v, nn)
    b%len = nn
    if (nn <= 64) b%letters(1:nn) = int(v(1:nn))
  end subroutine parse_braid

  logical function expected_ok(err, status)
    character(len=*), intent(in) :: err
    integer, intent(in) :: status
    if (err == "-") then
      expected_ok = status == 0
    else if (err(1:5) == "NoVal") then
      expected_ok = rm_error_kind(status) == RM_NO_VALUE
    else
      expected_ok = rm_error_kind(status) == RM_INVALID_INPUT
    end if
  end function expected_ok

  logical function laurent_matches(l, o, no)
    type(rm_laurent), intent(in) :: l
    integer(int64), intent(in) :: o(:)
    integer, intent(in) :: no
    integer :: i
    laurent_matches = .false.
    if (l%len /= no - 1) return
    if (l%len > 0 .and. l%low /= o(1)) return
    do i = 1, l%len
      if (l%coeffs(i) /= o(i + 1)) return
    end do
    laurent_matches = .true.
  end function laurent_matches

  logical function pd_matches(pd, o, no)
    type(rm_pd), intent(in) :: pd
    integer(int64), intent(in) :: o(:)
    integer, intent(in) :: no
    integer :: i
    pd_matches = .false.
    if (no < 1) return
    if (pd%count /= o(1) .or. no /= 1 + 5 * pd%count) return
    do i = 1, pd%count
      if (any(pd%crossings(:, i) /= o(2 + 5 * (i - 1):5 + 5 * (i - 1)))) return
      if (pd%signs(i) /= o(6 + 5 * (i - 1))) return
    end do
    pd_matches = .true.
  end function pd_matches

  logical function braid_matches(b, o, no)
    type(rm_braid), intent(in) :: b
    integer(int64), intent(in) :: o(:)
    integer, intent(in) :: no
    braid_matches = no == 1 + b%len .and. b%strands == o(1)
    if (braid_matches .and. b%len > 0) braid_matches = all(b%letters(1:b%len) == o(2:no))
  end function braid_matches

  logical function homfly_matches(h, o, no)
    type(rm_poly2), intent(in) :: h
    integer(int64), intent(in) :: o(:)
    integer, intent(in) :: no
    integer(int64) :: expect(32, 64)
    integer :: vlo, zlo, vn, zn, a, b, k
    homfly_matches = .false.
    if (no < 4) return
    vlo = int(o(1)); zlo = int(o(2)); vn = int(o(3)); zn = int(o(4))
    if (no /= 4 + vn * zn) return
    expect = 0
    k = 4
    do a = 0, vn - 1
      do b = 0, zn - 1
        k = k + 1
        expect(zlo + b - RM_POLY2_Z_MIN + 1, vlo + a - RM_POLY2_V_MIN + 1) = o(k)
      end do
    end do
    homfly_matches = all(h%coeffs == expect)
  end function homfly_matches

  subroutine run_row(name, pdt, braidt, intt, err, ot, nreplayed, nfail, casename)
    character(len=*), intent(in) :: name, pdt, braidt, intt, err, ot, casename
    integer, intent(inout) :: nreplayed, nfail
    type(rm_pd) :: pd, pdo
    type(rm_braid) :: b1, b2, bo
    type(rm_laurent) :: lau
    type(rm_poly2) :: hom
    integer(int64) :: o(5000), iv(10)
    integer(int64) :: lo, hi, det
    integer :: no, ni, status, val, bar, circles
    logical :: ok, flag, ran

    ran = .true.
    ok = .true.
    o = 0
    call ints(ot, ";", o, no)
    if (err /= "-") no = 0
    call ints(intt, ";", iv, ni)
    call parse_pd(pdt, pd)
    bar = index(braidt, "|")
    if (bar > 0) then
      call parse_braid(braidt(1:bar - 1), b1)
      call parse_braid(braidt(bar + 1:), b2)
    else if (braidt /= "-") then
      call parse_braid(braidt, b1)
    end if

    select case (name)
    case ("component_count")
      call rm_component_count(pd, val, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. val == o(1))
    case ("writhe")
      call rm_writhe(pd, val, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. val == o(1))
    case ("seifert_circle_count")
      call rm_seifert_circle_count(pd, val, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. val == o(1))
    case ("linking_number")
      call rm_linking_number(pd, int(iv(1)), int(iv(2)), val, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. val == o(1))
    case ("is_alternating")
      call rm_is_alternating(pd, flag, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. (flag .eqv. (o(1) /= 0)))
    case ("is_tricolorable")
      call rm_is_tricolorable(pd, flag, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. (flag .eqv. (o(1) /= 0)))
    case ("knot_determinant")
      call rm_knot_determinant(pd, det, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. det == o(1))
    case ("fox_coloring_count")
      call rm_fox_coloring_count(pd, int(iv(1)), lo, hi, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. (hi == 0 .and. lo == o(1)))
    case ("exponent_sum")
      call rm_exponent_sum(b1, val, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. val == o(1))
    case ("is_trivial_braid")
      call rm_is_trivial_braid(b1, flag, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. (flag .eqv. (o(1) /= 0)))
    case ("braids_equal")
      call rm_braids_equal(b1, b2, flag, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. (flag .eqv. (o(1) /= 0)))
    case ("sigma_compare")
      call rm_sigma_compare(b1, b2, val, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. val == o(1))
    case ("handle_reduce")
      call rm_handle_reduce(b1, bo, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. braid_matches(bo, o, no))
    case ("braid_closure")
      call rm_braid_closure(b1, pdo, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. pd_matches(pdo, o, no))
    case ("mirror")
      call rm_mirror(pd, pdo, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. pd_matches(pdo, o, no))
    case ("alexander_polynomial")
      call rm_alexander_polynomial(pd, lau, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. laurent_matches(lau, o, no))
    case ("conway_polynomial")
      call rm_conway_polynomial(pd, lau, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. laurent_matches(lau, o, no))
    case ("kauffman_bracket")
      call rm_kauffman_bracket(pd, lau, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. laurent_matches(lau, o, no))
    case ("jones_polynomial")
      call rm_jones_polynomial(pd, lau, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. laurent_matches(lau, o, no))
    case ("homfly_polynomial")
      call rm_homfly_polynomial(pd, hom, status)
      ok = expected_ok(err, status) .and. (err /= "-" .or. homfly_matches(hom, o, no))
    case default
      ran = .false.
    end select
    circles = 0
    if (.not. ran) return
    nreplayed = nreplayed + 1
    if (.not. ok) then
      nfail = nfail + 1
      if (nfail <= 20) write (error_unit, '(4A,I0)') "FAIL ", name, " ", casename, status
    end if
  end subroutine run_row

end program replay
