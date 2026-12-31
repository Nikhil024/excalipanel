// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What there was in a part of the time. */
public final class TimeSlice extends Thing {
    /** How many came to an end: they went live, or failed. */
    public Long ended() {
        return read("ended", Long.class);
    }

    public TimeSlice ended(Long value) {
        put("ended", value);
        return this;
    }

    public Long from() {
        return read("from", Long.class);
    }

    public TimeSlice from(Long value) {
        put("from", value);
        return this;
    }

    /** In milliseconds, in the middle. Missing if none says it. */
    public Long leadTime() {
        return read("leadTime", Long.class);
    }

    public TimeSlice leadTime(Long value) {
        put("leadTime", value);
        return this;
    }

    public Long live() {
        return read("live", Long.class);
    }

    public TimeSlice live(Long value) {
        put("live", value);
        return this;
    }

    public Long timeToRight() {
        return read("timeToRight", Long.class);
    }

    public TimeSlice timeToRight(Long value) {
        put("timeToRight", value);
        return this;
    }

    public Long until() {
        return read("until", Long.class);
    }

    public TimeSlice until(Long value) {
        put("until", value);
        return this;
    }

    /** How many failed or were taken back. */
    public Long wrong() {
        return read("wrong", Long.class);
    }

    public TimeSlice wrong(Long value) {
        put("wrong", value);
        return this;
    }
}
