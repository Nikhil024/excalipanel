// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Four numbers about how things are brought to an environment. */
public final class DeliveryNumbers extends Thing {
    /** The part that failed or was taken back, from 0 to 1. */
    public Figure changeFailureRate() {
        return read("changeFailureRate", Figure.class);
    }

    public DeliveryNumbers changeFailureRate(Figure value) {
        put("changeFailureRate", value);
        return this;
    }

    /** How many days are counted. It's less than the weeks have if the first release that's known is younger. */
    public Double days() {
        return read("days", Double.class);
    }

    public DeliveryNumbers days(Double value) {
        put("days", value);
        return this;
    }

    public Named environment() {
        return read("environment", Named.class);
    }

    public DeliveryNumbers environment(Named value) {
        put("environment", value);
        return this;
    }

    /** Milliseconds from the commit until it's live, in the middle. */
    public Figure leadTime() {
        return read("leadTime", Figure.class);
    }

    public DeliveryNumbers leadTime(Figure value) {
        put("leadTime", value);
        return this;
    }

    /** The same time in parts, the first one first. */
    public List<TimeSlice> parts() {
        return readList("parts", TimeSlice.class);
    }

    public DeliveryNumbers parts(List<TimeSlice> value) {
        put("parts", value);
        return this;
    }

    /** How many went live in a week. */
    public Figure perWeek() {
        return read("perWeek", Figure.class);
    }

    public DeliveryNumbers perWeek(Figure value) {
        put("perWeek", value);
        return this;
    }

    /** Milliseconds from going wrong until it was right again, in the middle. */
    public Figure timeToRight() {
        return read("timeToRight", Figure.class);
    }

    public DeliveryNumbers timeToRight(Figure value) {
        put("timeToRight", value);
        return this;
    }

    public Long weeks() {
        return read("weeks", Long.class);
    }

    public DeliveryNumbers weeks(Long value) {
        put("weeks", value);
        return this;
    }
}
