// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A connection on a diagram. Its name and direction are only in the connection. */
public final class EdgeView extends Thing {
    public String connection() {
        return read("connection", String.class);
    }

    public EdgeView connection(String value) {
        put("connection", value);
        return this;
    }

    public List<Double> end() {
        return readList("end", Double.class);
    }

    public EdgeView end(List<Double> value) {
        put("end", value);
        return this;
    }

    /** The placement that shows where the connection comes from. */
    public String from() {
        return read("from", String.class);
    }

    public EdgeView from(String value) {
        put("from", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public EdgeView id(String value) {
        put("id", value);
        return this;
    }

    /** Where the label is along the line, from 0 to 1. */
    public Double labelAt() {
        return read("labelAt", Double.class);
    }

    public EdgeView labelAt(Double value) {
        put("labelAt", value);
        return this;
    }

    /** Whether the connection is between things inside these objects. */
    public Boolean lower() {
        return read("lower", Boolean.class);
    }

    public EdgeView lower(Boolean value) {
        put("lower", value);
        return this;
    }

    /** The whole line, with its ends. Without any it's worked out. */
    public List<List<Double>> points() {
        return readList("points", List.class);
    }

    public EdgeView points(List<List<Double>> value) {
        put("points", value);
        return this;
    }

    public Route route() {
        return read("route", Route.class);
    }

    public EdgeView route(Route value) {
        put("route", value);
        return this;
    }

    /** Where it aims in the first object, as a fraction of its size. */
    public List<Double> start() {
        return readList("start", Double.class);
    }

    public EdgeView start(List<Double> value) {
        put("start", value);
        return this;
    }

    public Style style() {
        return read("style", Style.class);
    }

    public EdgeView style(Style value) {
        put("style", value);
        return this;
    }

    /** The placement that shows where it goes to. */
    public String to() {
        return read("to", String.class);
    }

    public EdgeView to(String value) {
        put("to", value);
        return this;
    }

    /** Where `points` start from, as in an arrow. */
    public Double x() {
        return read("x", Double.class);
    }

    public EdgeView x(Double value) {
        put("x", value);
        return this;
    }

    public Double y() {
        return read("y", Double.class);
    }

    public EdgeView y(Double value) {
        put("y", value);
        return this;
    }
}
