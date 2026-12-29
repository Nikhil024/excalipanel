package io.github.nikhil024.excalipanel;

/**
 * What came back.
 *
 * @param value nothing if there's nothing to say
 * @param revision of the landscape that it's of, to be sent with a change. Nothing if it isn't about one
 */
public record Answer<T>(T value, Long revision) {}
