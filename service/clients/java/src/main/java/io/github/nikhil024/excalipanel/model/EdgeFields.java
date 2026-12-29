// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A connection on a diagram. A new one needs `connection`. If it doesn't say which placements it's between, these are found. */
public final class EdgeFields extends Thing {
    public String connection() {
        return read("connection", String.class);
    }

    public EdgeFields connection(String value) {
        put("connection", value);
        return this;
    }

    public List<Double> end() {
        return readList("end", Double.class);
    }

    public EdgeFields end(List<Double> value) {
        put("end", value);
        return this;
    }

    public String frameId() {
        return read("frameId", String.class);
    }

    public EdgeFields frameId(String value) {
        put("frameId", value);
        return this;
    }

    /** A placement, and not an object. */
    public String from() {
        return read("from", String.class);
    }

    public EdgeFields from(String value) {
        put("from", value);
        return this;
    }

    public List<String> groupIds() {
        return readList("groupIds", String.class);
    }

    public EdgeFields groupIds(List<String> value) {
        put("groupIds", value);
        return this;
    }

    /** Where the label is along the line, from 0 to 1. */
    public Double labelAt() {
        return read("labelAt", Double.class);
    }

    public EdgeFields labelAt(Double value) {
        put("labelAt", value);
        return this;
    }

    public Boolean locked() {
        return read("locked", Boolean.class);
    }

    public EdgeFields locked(Boolean value) {
        put("locked", value);
        return this;
    }

    /** Whether the connection is between things inside of these objects. */
    public Boolean lower() {
        return read("lower", Boolean.class);
    }

    public EdgeFields lower(Boolean value) {
        put("lower", value);
        return this;
    }

    public List<double[]> points() {
        return readList("points", double[].class);
    }

    public EdgeFields points(List<double[]> value) {
        put("points", value);
        return this;
    }

    public Route route() {
        return read("route", Route.class);
    }

    public EdgeFields route(Route value) {
        put("route", value);
        return this;
    }

    public List<Double> start() {
        return readList("start", Double.class);
    }

    public EdgeFields start(List<Double> value) {
        put("start", value);
        return this;
    }

    public StyleFields style() {
        return read("style", StyleFields.class);
    }

    public EdgeFields style(StyleFields value) {
        put("style", value);
        return this;
    }

    public String to() {
        return read("to", String.class);
    }

    public EdgeFields to(String value) {
        put("to", value);
        return this;
    }

    public Double x() {
        return read("x", Double.class);
    }

    public EdgeFields x(Double value) {
        put("x", value);
        return this;
    }

    public Double y() {
        return read("y", Double.class);
    }

    public EdgeFields y(Double value) {
        put("y", value);
        return this;
    }
}
