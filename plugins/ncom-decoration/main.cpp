#define WLR_USE_UNSTABLE

#include <algorithm>
#include <any>
#include <cmath>
#include <numbers>
#include <string>
#include <vector>

#include <linux/input-event-codes.h>

#include <hyprland/src/Compositor.hpp>
#include <hyprland/src/plugins/PluginAPI.hpp>
#include <hyprland/src/event/EventBus.hpp>

#include <hyprland/src/devices/IPointer.hpp>
#include <hyprland/src/helpers/memory/Memory.hpp>
#include <hyprland/src/helpers/MiscFunctions.hpp>

#include <hyprland/src/config/shared/actions/ConfigActions.hpp>
#include <hyprland/src/desktop/state/WindowState.hpp>
#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/desktop/view/window/WindowPresentation.hpp>

#include <hyprland/src/layout/LayoutManager.hpp>
#include <hyprland/src/layout/target/Target.hpp>

#include <hyprland/src/render/Renderer.hpp>
#include <hyprland/src/render/WindowRenderPresentation.hpp>
#include <hyprland/src/render/decorations/IHyprWindowDecoration.hpp>
#include <hyprland/src/render/decorations/DecorationPositioner.hpp>
#include <hyprland/src/render/pass/RectPassElement.hpp>

namespace {

HANDLE g_handle = nullptr;

constexpr const char* TOP_NAME = "NCOM/Top";
constexpr const char* BOTTOM_NAME = "NCOM/Bottom";

const CHyprColor COLOR_BG{
    0.075F, 0.095F, 0.145F, 0.94F
};

const CHyprColor COLOR_PANEL{
    0.105F, 0.145F, 0.215F, 0.98F
};

const CHyprColor COLOR_ACCENT{
    0.77F, 0.85F, 0.97F, 1.0F
};

const CHyprColor COLOR_CLOSE{
    0.91F, 0.38F, 0.43F, 1.0F
};

const CHyprColor COLOR_MOVE{
    0.40F, 0.68F, 0.98F, 1.0F
};

const CHyprColor COLOR_RESIZE{
    0.64F, 0.83F, 0.98F, 1.0F
};

void paintRect(
    Render::CRenderContext& ctx,
    PHLMONITOR monitor,
    const Render::SWindowRenderPresentation& presentation,
    const CBox& globalBox,
    const CHyprColor& color,
    double radius
) {
    if (!monitor || globalBox.w <= 0 || globalBox.h <= 0)
        return;

    CBox pixelBox = globalBox.copy()
        .translate(-monitor->m_position + presentation.floatingOffset)
        .scale(monitor->m_scale)
        .round();

    CRectPassElement::SRectData data{};
    data.box = pixelBox;
    data.color = color;
    data.round = static_cast<int>(
        std::round(radius * monitor->m_scale)
    );
    data.roundingPower = 2.0F;
    data.workspacePresentation = presentation;

    g_pHyprRenderer->addPassElement(
        ctx,
        makeUnique<CRectPassElement>(data)
    );
}


class NcomResizeCornerBottomLeft final {
public:
    bool updateHover(
        const CBox& decorationBox,
        const Vector2D& pointer
    ) {
        const bool hovered = hitArea(decorationBox).containsPoint(pointer);

        if (hovered == m_hovered)
            return false;

        m_hovered = hovered;
        return true;
    }

    void draw(
        Render::CRenderContext& ctx,
        PHLMONITOR monitor,
        const Render::SWindowRenderPresentation& presentation,
        const CBox& box
    ) const {
        if (!m_hovered)
            return;

        constexpr double radius = 10.0;
        constexpr int segments = 8;

        // Quarter-circle arch joining the left and bottom edges.
        for (int i = 0; i <= segments; ++i) {
            const double angle =
                (std::numbers::pi / 2.0) * i / segments;

            const double x =
                box.x + 2.0 + radius * std::sin(angle);

            const double y =
                box.y + box.h - 2.0 - radius * std::cos(angle);

            paintRect(
                ctx, monitor, presentation,
                {x - 1.8, y - 1.8, 3.6, 3.6},
                COLOR_RESIZE, 1.8
            );
        }
    }

    bool handleButton(
        PHLWINDOW window,
        const CBox& decorationBox,
        const Vector2D& pointer
    ) const {
        if (!hitArea(decorationBox).containsPoint(pointer))
            return false;

        if (!g_layoutManager)
            return false;

        auto target = window->layoutTarget();
        if (!target)
            return false;

        g_layoutManager->beginDragTarget(
            target,
            MBIND_RESIZE,
            Layout::CORNER_BOTTOMLEFT
        );

        return true;
    }

private:
    static constexpr double HIT_WIDTH = 28.0;
    bool m_hovered = false;

    CBox hitArea(const CBox& box) const {
        return {
            box.x,
            box.y,
            HIT_WIDTH,
            box.h
        };
    }
};

class NcomWindowDecoration final : public IHyprWindowDecoration {
public:
    NcomWindowDecoration(PHLWINDOW window, bool top)
        : IHyprWindowDecoration(window),
          m_window(window),
          m_top(top) {}

    SDecorationPositioningInfo getPositioningInfo() override {
        SDecorationPositioningInfo info;

        info.policy = DECORATION_POSITION_STICKY;
        info.priority = 10020;
        info.reserved = true;

        if (m_top) {
            info.edges = DECORATION_EDGE_TOP;
            info.desiredExtents = {{0, 30}, {0, 0}};
        } else {
            info.edges = DECORATION_EDGE_BOTTOM;
            info.desiredExtents = {{0, 0}, {0, 14}};
        }

        return info;
    }

    void onPositioningReply(
        const SDecorationPositioningReply& reply
    ) override {
        m_assigned = reply.assignedGeometry;
    }

    eDecorationType getDecorationType() override {
        return DECORATION_CUSTOM;
    }

    eDecorationLayer getDecorationLayer() override {
        return DECORATION_LAYER_OVER;
    }

    uint64_t getDecorationFlags() override {
        return DECORATION_ALLOWS_MOUSE_INPUT |
               DECORATION_PART_OF_MAIN_WINDOW;
    }

    std::string getDisplayName() override {
        return m_top ? TOP_NAME : BOTTOM_NAME;
    }

    void updatePointerHover(const Vector2D& pointer) {
        if (m_top)
            return;

        auto window = m_window.lock();
        if (!window)
            return;

        const auto presentation =
            window->presentation().renderPresentation();

        if (m_bottomLeftResizeCorner.updateHover(
                globalBox(presentation), pointer)) {
            damageEntire();
        }
    }

    void updateWindow(PHLWINDOW) override {
        damageEntire();
    }

    void damageEntire() override {
        auto window = m_window.lock();

        if (!window || !g_pHyprRenderer)
            return;

        const auto presentation =
            window->presentation().renderPresentation();

        const CBox box = globalBox(presentation);

        if (box.w > 0 && box.h > 0)
            g_pHyprRenderer->damageBox(box);
    }

    void draw(
        Render::CRenderContext& ctx,
        PHLMONITOR monitor,
        const float& alpha,
        const Render::SWindowRenderPresentation& presentation
    ) override {
        if (!monitor || alpha <= 0.0F)
            return;

        const CBox box = globalBox(presentation);

        if (box.w <= 0 || box.h <= 0)
            return;

        if (m_top)
            drawTop(ctx, monitor, presentation, box);
        else
            drawBottom(ctx, monitor, presentation, box);
    }

    bool onInputOnDeco(
        const eInputType type,
        const Vector2D& coordinates,
        std::any data
    ) override {
        if (type != INPUT_TYPE_BUTTON)
            return false;

        const auto* event =
            std::any_cast<IPointer::SButtonEvent>(&data);

        if (!event ||
            event->button != BTN_LEFT ||
            event->state != WL_POINTER_BUTTON_STATE_PRESSED)
            return false;

        auto window = m_window.lock();

        if (!window || !g_layoutManager)
            return false;

        const auto presentation =
            window->presentation().renderPresentation();

        const CBox box = globalBox(presentation);

        if (!box.containsPoint(coordinates))
            return false;

        if (!m_top)
            return m_bottomLeftResizeCorner.handleButton(
                window, box, coordinates
            );

        return handleTop(window, box, coordinates);
    }

private:
    PHLWINDOWREF m_window;
    bool m_top = false;
    bool m_menuOpen = false;
    CBox m_assigned;
    NcomResizeCornerBottomLeft m_bottomLeftResizeCorner;

    uint32_t edge() const {
        return m_top
            ? DECORATION_EDGE_TOP
            : DECORATION_EDGE_BOTTOM;
    }

    CBox globalBox(
        const Render::SWindowRenderPresentation& presentation
    ) const {
        CBox box = m_assigned;

        box.translate(
            g_pDecorationPositioner->getEdgeDefinedPoint(
                edge(), m_window
            )
        );

        box.translate(presentation.workspaceOffset);

        return box;
    }

    CBox menuBox(const CBox& box) const {
        return {
            box.x + box.w / 2.0 - 53.0,
            box.y + 4.0,
            106.0,
            box.h - 8.0
        };
    }

    void drawTop(
        Render::CRenderContext& ctx,
        PHLMONITOR monitor,
        const Render::SWindowRenderPresentation& p,
        const CBox& b
    ) {
        paintRect(ctx, monitor, p, b, COLOR_BG, 9.0);

        const double centerY = b.y + b.h / 2.0;

        // Rounded draggable pill.
        paintRect(
            ctx, monitor, p,
            {b.x + 18.0, centerY - 3.5, 28.0, 7.0},
            COLOR_ACCENT, 3.5
        );

        if (m_menuOpen) {
            const CBox menu = menuBox(b);

            paintRect(ctx, monitor, p, menu, COLOR_PANEL, 7.0);

            const double slotWidth = (menu.w - 12.0) / 3.0;

            for (int i = 0; i < 3; ++i) {
                CBox button{
                    menu.x + 3.0 + i * (slotWidth + 3.0),
                    menu.y + 3.0,
                    slotWidth,
                    menu.h - 6.0
                };

                const CHyprColor& color =
                    i == 0 ? COLOR_MOVE :
                    i == 1 ? COLOR_CLOSE :
                             COLOR_RESIZE;

                paintRect(
                    ctx, monitor, p, button, color, 5.0
                );

                // Simple recognizable glyphs.
                if (i == 0) {
                    paintRect(
                        ctx, monitor, p,
                        {button.x + 5, button.y + 7,
                         button.w - 10, 3},
                        COLOR_BG, 2
                    );
                } else if (i == 1) {
                    paintRect(
                        ctx, monitor, p,
                        {button.x + button.w / 2 - 3,
                         button.y + button.h / 2 - 3,
                         6, 6},
                        COLOR_BG, 3
                    );
                } else {
                    paintRect(
                        ctx, monitor, p,
                        {button.x + 6, button.y + 6, 9, 3},
                        COLOR_BG, 1.5
                    );
                    paintRect(
                        ctx, monitor, p,
                        {button.x + 12, button.y + 6, 3, 9},
                        COLOR_BG, 1.5
                    );
                }
            }
        } else {
            // Three centered menu dots.
            for (int i = -1; i <= 1; ++i) {
                paintRect(
                    ctx, monitor, p,
                    {
                        b.x + b.w / 2.0 + i * 8.0 - 2.0,
                        centerY - 2.0,
                        4.0, 4.0
                    },
                    COLOR_ACCENT, 2.0
                );
            }
        }

        // Close arc in the upper-right corner.
        const double cx = b.x + b.w - 14.0;
        const double cy = b.y + 14.0;

        for (int i = 0; i <= 7; ++i) {
            const double t =
                (std::numbers::pi / 2.0) * i / 7.0;

            const double x = cx + 8.0 * std::sin(t);
            const double y = cy - 8.0 * std::cos(t);

            paintRect(
                ctx, monitor, p,
                {x - 1.6, y - 1.6, 3.2, 3.2},
                COLOR_ACCENT, 1.6
            );
        }
    }

    void drawBottom(
        Render::CRenderContext& ctx,
        PHLMONITOR monitor,
        const Render::SWindowRenderPresentation& p,
        const CBox& b
    ) {
        // Only the bottom-left component is enabled in this test build.
        m_bottomLeftResizeCorner.draw(ctx, monitor, p, b);
    }

    void beginMove(PHLWINDOW window) {
        auto target = window->layoutTarget();

        if (target)
            g_layoutManager->beginDragTarget(
                target, MBIND_MOVE
            );
    }

    void beginResize(PHLWINDOW window, Layout::eRectCorner corner) {
        auto target = window->layoutTarget();

        if (target)
            g_layoutManager->beginDragTarget(
                target, MBIND_RESIZE, corner
            );
    }

    bool handleTop(
        PHLWINDOW window,
        const CBox& box,
        const Vector2D& point
    ) {
        if (m_menuOpen) {
            const CBox menu = menuBox(box);

            if (menu.containsPoint(point)) {
                const double slotWidth = (menu.w - 12.0) / 3.0;
                const int slot = std::clamp(
                    static_cast<int>(
                        (point.x - menu.x - 3.0) /
                        (slotWidth + 3.0)
                    ),
                    0, 2
                );

                m_menuOpen = false;

                if (slot == 0)
                    beginMove(window);
                else if (slot == 1)
                    (void)Config::Actions::closeWindow(window);
                else
                    beginResize(window, Layout::CORNER_BOTTOMRIGHT);

                damageEntire();
                return true;
            }

            m_menuOpen = false;
            damageEntire();
        }

        // Pill = drag / move window.
        if (point.x >= box.x + 12.0 &&
            point.x <= box.x + 54.0) {
            beginMove(window);
            return true;
        }

        // Dots = open the quick-action menu.
        if (std::abs(point.x - (box.x + box.w / 2.0)) < 17.0) {
            m_menuOpen = true;
            damageEntire();
            return true;
        }

        // Upper-right arc = close window.
        if (point.x >= box.x + box.w - 25.0 &&
            point.y <= box.y + 27.0) {
            (void)Config::Actions::closeWindow(window);
            return true;
        }

        return false;
    }
};

void attachWindow(PHLWINDOW window) {
    if (!window || window->isHidden() || !g_handle)
        return;

    for (const auto& deco : window->presentation().decorations()) {
        if (deco->getDisplayName() == BOTTOM_NAME)
            return;
    }

    SP<IHyprWindowDecoration> bottom =
        Hyprutils::Memory::makeShared<NcomWindowDecoration>(
            window, false
        );

    HyprlandAPI::addWindowDecoration(
        g_handle, window, std::move(bottom)
    );
}

} // namespace

APICALL EXPORT std::string PLUGIN_API_VERSION() {
    return HYPRLAND_API_VERSION;
}

APICALL EXPORT PLUGIN_DESCRIPTION_INFO PLUGIN_INIT(HANDLE handle) {
    g_handle = handle;

    const char* serverHashPtr = __hyprland_api_get_hash();
    const char* clientHashPtr = __hyprland_api_get_client_hash();

    const std::string compositorHash = serverHashPtr;
    const std::string clientHash = clientHashPtr;

    if (compositorHash != clientHash) {
        throw std::runtime_error(
            "NCOM decoration ABI mismatch: compositor=" +
            compositorHash + ", plugin=" + clientHash
        );
    }

    [[maybe_unused]] static auto OPEN_LISTENER =
        Event::bus()->m_events.window.open.listen(
            [](PHLWINDOW window) {
                attachWindow(window);
            }
        );

    [[maybe_unused]] static auto POINTER_MOVE_LISTENER =
        Event::bus()->m_events.input.mouse.move.listen(
            [](const Vector2D& pointer, Event::SCallbackInfo&) {
                for (const auto& window : Desktop::windowState()->windows()) {
                    if (!window || window->isHidden())
                        continue;

                    for (const auto& deco : window->presentation().decorations()) {
                        if (deco->getDisplayName() != BOTTOM_NAME)
                            continue;

                        static_cast<NcomWindowDecoration*>(
                            deco.get()
                        )->updatePointerHover(pointer);
                    }
                }
            }
        );

    // Attach to windows that already exist.
    for (const auto& window : Desktop::windowState()->windows()) {
        if (validMapped(window))
            attachWindow(window);
    }

    return {
        "NCOM Decoration",
        "Native NCOM window chrome and controls",
        "NCOM",
        "0.1.0"
    };
}

APICALL EXPORT void PLUGIN_EXIT() {
    if (!g_handle)
        return;

    for (const auto& window : Desktop::windowState()->windows()) {
        std::vector<IHyprWindowDecoration*> remove;

        for (const auto& deco : window->presentation().decorations()) {
            const auto name = deco->getDisplayName();

            if (name == TOP_NAME || name == BOTTOM_NAME)
                remove.push_back(deco.get());
        }

        for (auto* deco : remove)
            HyprlandAPI::removeWindowDecoration(g_handle, deco);
    }

    g_handle = nullptr;
}
