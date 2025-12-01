from visualization.visualize import foo


def test_foo_even():
    assert foo(2)


def test_foo_odd():
    assert not foo(1)
