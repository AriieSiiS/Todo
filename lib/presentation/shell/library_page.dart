part of 'app_shell.dart';

enum _LibraryContextAction {
  pages,
  start,
  complete,
  rating,
  progress,
  edit,
  delete,
}

enum _LibraryOverviewMode { columns, covers }

class _LibraryOverviewFilters {
  final search = TextEditingController();
  LibrarySortOrder order = LibrarySortOrder.newestFirst;
  String? universe;
  String? saga;
}

class LibraryPage extends StatefulWidget {
  const LibraryPage({required this.controller, super.key});

  final TodoWorkspace controller;

  @override
  State<LibraryPage> createState() => _LibraryPageState();
}

class _LibraryPageState extends State<LibraryPage> {
  LibraryItemType? _typeFilter;
  LibraryItemType? _goalsTypeFilter;
  _LibraryOverviewMode _overviewMode = _LibraryOverviewMode.covers;
  _LibraryOverviewMode _goalsOverviewMode = _LibraryOverviewMode.covers;
  final _libraryFilters = _LibraryOverviewFilters();
  final _goalFilters = _LibraryOverviewFilters();
  late int _year = DateTime.now().year;
  late int _goalYear = DateTime.now().year;
  LibraryItemStatus? _goalStatus;
  double? _minRating;
  bool _showAllStatuses = false;
  final _filteredTypeKey = GlobalKey<_LibraryFilteredTypePanelState>();
  final _filteredGoalsKey = GlobalKey<_LibraryFilteredTypePanelState>();
  bool _refreshingGames = false;

  TodoWorkspace get controller => widget.controller;

  @override
  void initState() {
    super.initState();
    unawaited(_cargarColecciones().then((_) {
      _enlazarBibliotecaConCatalogo(controller);
      _disolverColeccionesSinObras(controller);
      if (mounted) setState(() {});
    }));
    _typeFilter = controller.libraryTypeView;
    // Completados era el valor histórico inicial, así que Todo es la nueva
    // vista inicial. Los filtros Pendiente y En curso sí representan una
    // elección anterior persistida y se mantienen al volver a abrir.
    _showAllStatuses =
        controller.libraryStatusView == LibraryItemStatus.completed;
  }

  @override
  void dispose() {
    _libraryFilters.search.dispose();
    _goalFilters.search.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final tabs = controller.visibilitySettings.visibleTabs(AppSection.library);
    final areas = LibraryAreaView.values
        .where((area) => tabs.contains(area.name))
        .toList();
    final area = areas.contains(controller.libraryAreaView)
        ? controller.libraryAreaView
        : areas.first;
    final isGoals = area == LibraryAreaView.goals;
    final filters = isGoals ? _goalFilters : _libraryFilters;
    final selectedType = isGoals ? _goalsTypeFilter : _typeFilter;
    final year = isGoals ? _goalYear : _year;
    final status = isGoals
        ? _goalStatus
        : _showAllStatuses
            ? null
            : controller.libraryStatusView;
    final goalYears = isGoals
        ? {
            for (final goal in controller.libraryGoals)
              goal.linkedLibraryItemId: goal.targetYear,
          }
        : null;
    final source = goalYears == null
        ? controller.libraryItems
        : controller.libraryItems
            .where((item) => goalYears[item.id] == year)
            .toList();
    final statusFilteredItems =
        _filteredItems(source, status, isGoals: isGoals);
    final items = selectedType == null
        ? _filterAndSortAllItems(statusFilteredItems, filters)
        : _sortedItems(statusFilteredItems);
    final currentYear = DateTime.now().year;
    final availableYears = <int>{
      currentYear,
      if (isGoals) ...[
        currentYear + 1,
        for (final goal in controller.libraryGoals) goal.targetYear,
      ] else
        for (final item in controller.libraryItems)
          if (item.completedDate != null) item.completedDate!.year,
    }.toList()
      ..sort((left, right) => right.compareTo(left));
    final wide = MediaQuery.sizeOf(context).width >= 1320;
    final allUniverses =
        _libraryDistinctNames(statusFilteredItems.map((i) => i.universeName));
    final allSagas = _libraryDistinctNames(statusFilteredItems
        .where((i) =>
            filters.universe == null || i.universeName == filters.universe)
        .map((i) => i.collectionName));
    final allFilters = <Widget>[
      if (allUniverses.isNotEmpty)
        _LibraryFilterButton(
          tooltip: 'Filtrar por universo',
          allLabel: 'Universos',
          selected: filters.universe,
          options: allUniverses,
          onSelected: (value) => setState(() {
            filters.universe = value;
            filters.saga = null;
          }),
        ),
      if (allSagas.isNotEmpty)
        _LibraryFilterButton(
          tooltip: 'Filtrar por saga',
          allLabel: 'Sagas',
          selected: filters.saga,
          options: allSagas,
          onSelected: (value) => setState(() => filters.saga = value),
        ),
    ];

    final mainContent = _LibraryMainContent(
      filteredTypeKey: isGoals ? _filteredGoalsKey : _filteredTypeKey,
      controller: controller,
      items: items,
      selectedType: selectedType,
      onSelectedTypeChanged: (type) => setState(() {
        if (isGoals) {
          _goalsTypeFilter = type;
        } else {
          controller.setLibraryTypeView(type);
          _typeFilter = type;
        }
      }),
      status: status,
      goalYear: isGoals ? year : null,
      overviewMode: isGoals ? _goalsOverviewMode : _overviewMode,
      onOverviewModeChanged: (mode) => setState(() {
        if (isGoals) {
          _goalsOverviewMode = mode;
        } else {
          _overviewMode = mode;
        }
      }),
      allSearchController: filters.search,
      allFilters: allFilters,
      allSortOrder: filters.order,
      onAllSearchChanged: () => setState(() {}),
      onAllSortChanged: (order) => setState(() => filters.order = order),
      fillAvailableHeight: wide,
    );
    final sidePanel = _LibrarySidePanel(
      controller: controller,
      items: source,
      year: year,
      goalYearCounts: isGoals
          ? {
              for (final target in availableYears)
                target: controller.libraryGoals
                    .where((goal) => goal.targetYear == target)
                    .length,
            }
          : null,
    );

    return DefaultTabController(
      key: ValueKey(tabs.join(',')),
      length: tabs.length,
      initialIndex: areas.indexOf(area),
      child: Padding(
        padding: const EdgeInsets.fromLTRB(22, 18, 22, 20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            ConstrainedBox(
              constraints: const BoxConstraints(minHeight: 48),
              child: _LibraryHeader(
                year: year,
                currentYear: currentYear,
                availableYears: availableYears,
                isGoals: isGoals,
                showBookActions: area != LibraryAreaView.collections &&
                    selectedType == LibraryItemType.book,
                showGameActions: area != LibraryAreaView.collections &&
                    selectedType == LibraryItemType.game,
                refreshingGames: _refreshingGames,
                onRefreshGames: () => _refreshVisibleGames(isGoals: isGoals),
                libraryStatus: status,
                onYearChanged: (year) => setState(() {
                  if (isGoals) {
                    _goalYear = year;
                  } else {
                    _year = year;
                  }
                }),
                onReadingClub: controller.visibilitySettings.readingClubVisible
                    ? () => _showReadingClubDialog(context, controller)
                    : null,
                onQuotes: () => showDialog<void>(
                  context: context,
                  builder: (_) => ListenableBuilder(
                    listenable: controller,
                    builder: (context, child) => LibraryQuotesDialog(
                      books: controller.libraryItems,
                      onEdit: (book, quote) => showDialog<void>(
                        context: context,
                        builder: (_) => _BookQuoteEditDialog(
                          controller: controller,
                          itemId: book.id,
                          quote: quote,
                        ),
                      ),
                      onDelete: (book, quote) {
                        final id = quote['id'];
                        if (id is String) {
                          controller.deleteBookQuote(book.id, id);
                        }
                      },
                    ),
                  ),
                ),
                onYearSummary: () => abrirCentroWrapped(context,
                    biblioteca: () => controller.libraryItems,
                    propositos: () => controller.libraryGoals),
                onStatistics: () => showDialog<void>(
                    context: context,
                    builder: (_) => ListenableBuilder(
                        listenable: controller,
                        builder: (context, child) =>
                            AnnualReadingStatisticsDialog(
                                books: controller.libraryItems,
                                goals: controller.libraryGoals,
                                coverBuilder: (book) => _LibraryCoverImage(
                                    source: book.coverUrl, type: book.type),
                                onOpenBook: (book) => unawaited(
                                    _showLibraryItemDetails(
                                        context, controller, [book], book))))),
                onAdd: area == LibraryAreaView.goals
                    ? _showAddGoalDialog
                    : _showAddDialog,
              ),
            ),
            const SizedBox(height: 6),
            _SectionTabBar(
              labels: tabs
                  .map((id) =>
                      AppVisibilitySettings.tabs[AppSection.library]![id]!)
                  .toList(),
              onTap: (index) {
                final next = areas[index];
                controller.setLibraryAreaView(next);
                setState(() {});
              },
            ),
            if (area != LibraryAreaView.collections) ...[
              const SizedBox(height: 12),
              _LibraryStatusTabs(
                status: status,
                onChanged: (value) {
                  setState(() {
                    if (isGoals) {
                      _goalStatus = value;
                      return;
                    }
                    _showAllStatuses = value == null;
                    if (value != null) {
                      controller.setLibraryStatusView(value);
                    }
                    if (value == LibraryItemStatus.completed &&
                        !availableYears.contains(_year)) {
                      _year = currentYear;
                    }
                  });
                },
              ),
            ],
            const SizedBox(height: 14),
            Expanded(
              child: area == LibraryAreaView.collections
                  ? _ColeccionesVista(
                      controller: controller,
                      tipo: _typeFilter,
                      onTipo: (type) {
                        controller.setLibraryTypeView(type);
                        setState(() => _typeFilter = type);
                      },
                    )
                  : wide
                      ? Row(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Expanded(child: mainContent),
                            const SizedBox(width: 18),
                            SizedBox(
                              width: 330,
                              child: SingleChildScrollView(child: sidePanel),
                            ),
                          ],
                        )
                      : ListView(
                          children: [
                            mainContent,
                            const SizedBox(height: 16),
                            sidePanel,
                          ],
                        ),
            ),
          ],
        ),
      ),
    );
  }

  List<LibraryItem> _filteredItems(
    List<LibraryItem> source,
    LibraryItemStatus? status, {
    required bool isGoals,
  }) {
    return source
        .where((item) => status == null || item.status == status)
        .where((item) =>
            isGoals ||
            status != LibraryItemStatus.completed ||
            item.yearGroup == _year)
        .where(
            (item) => _minRating == null || (item.rating ?? -1) >= _minRating!)
        .toList();
  }

  List<LibraryItem> _sortedItems(List<LibraryItem> source) {
    return _sortLibraryItems(source, LibrarySortOrder.newestFirst);
  }

  List<LibraryItem> _filterAndSortAllItems(
      List<LibraryItem> source, _LibraryOverviewFilters filters) {
    final query = filters.search.text.trim().paraBuscar;
    final filtered = source
        .where((item) =>
            filters.universe == null || item.universeName == filters.universe)
        .where((item) =>
            filters.saga == null || item.collectionName == filters.saga)
        .where((item) =>
            query.isEmpty || _searchableText(item).paraBuscar.contains(query))
        .toList();
    return _sortLibraryItems(
        filtered, _effectiveSortOrderForAll(filters.order));
  }

  Future<void> _refreshVisibleGames({required bool isGoals}) async {
    if (_refreshingGames) return;
    final key = isGoals ? _filteredGoalsKey : _filteredTypeKey;
    final games = key.currentState?.visibleItems
            .where((item) => item.type == LibraryItemType.game)
            .toList() ??
        [];
    final messenger = ScaffoldMessenger.of(context);
    void message(String text) {
      messenger.hideCurrentSnackBar();
      messenger.showSnackBar(SnackBar(
          content: Text(text),
          persist: false,
          duration: const Duration(seconds: 4)));
    }

    if (games.isEmpty) {
      message('No hay juegos en esta vista.');
      return;
    }
    setState(() => _refreshingGames = true);
    var updated = 0, skipped = 0, failed = 0;
    var newAchievements = 0, withoutBaseline = 0;
    final results = <int, bool>{};
    try {
      final catalog = await controller.steam.games(refresh: true);
      for (final game in games) {
        try {
          final appId =
              await controller.steam.linkedApp(game.id, game.title, catalog);
          if (appId == null) {
            skipped++;
            continue;
          }
          final binding = await controller.steam.binding(game.id);
          if (binding['appid'] != appId) {
            await controller.steam.link(game.id, appId,
                title: game.title,
                expectedVersion: binding['link_version'] as String?);
          }
          if (!results.containsKey(appId)) {
            results[appId] = false;
            final previous = await controller.steam.savedAchievements(game.id);
            final refreshed =
                await controller.steam.achievements(appId, refresh: true);
            if (previous?['achievements'] is List) {
              Set<String> unlockedIds(Map<String, dynamic> data) => {
                    for (final entry
                        in (data['achievements'] as List).whereType<Map>())
                      if (entry['unlocked'] == true && entry['id'] is String)
                        entry['id'] as String,
                  };
              newAchievements += unlockedIds(refreshed)
                  .difference(unlockedIds(previous!))
                  .length;
            } else {
              withoutBaseline++;
            }
            results[appId] = true;
          }
          if (results[appId] == true) {
            updated++;
          } else {
            failed++;
          }
        } catch (_) {
          failed++;
        }
      }
      if (mounted) {
        message([
          'Actualizados: $updated',
          'Logros nuevos: $newAchievements',
          if (withoutBaseline > 0) 'Sin referencia previa: $withoutBaseline',
          if (skipped > 0) 'Sin enlace: $skipped',
          if (failed > 0) 'Con errores: $failed',
        ].join(' · '));
      }
    } catch (error) {
      if (mounted) {
        message(error is FormatException
            ? error.message
            : 'No se pudieron actualizar los logros de Steam.');
      }
    } finally {
      if (mounted) setState(() => _refreshingGames = false);
    }
  }

  Future<void> _showAddDialog() async {
    await showDialog<void>(
      context: context,
      builder: (context) => _LibraryItemDialog(
        controller: controller,
        initialStatus: controller.libraryStatusView,
      ),
    );
    if (mounted) {
      setState(() {});
    }
  }

  Future<void> _showAddGoalDialog([LibraryItemType? type]) async {
    await showDialog<void>(
      context: context,
      builder: (context) => _LibraryGoalDialog(
        controller: controller,
        year: _goalYear,
        initialType: type,
      ),
    );
    if (mounted) {
      setState(() {});
    }
  }
}

class _LibraryHeader extends StatelessWidget {
  const _LibraryHeader({
    required this.year,
    required this.currentYear,
    required this.availableYears,
    required this.isGoals,
    required this.showBookActions,
    required this.libraryStatus,
    required this.onYearChanged,
    required this.onAdd,
    required this.onStatistics,
    required this.onYearSummary,
    required this.onQuotes,
    required this.showGameActions,
    required this.refreshingGames,
    required this.onRefreshGames,
    this.onReadingClub,
  });

  /// Abre el club de lectura; nulo si está desactivado en Ajustes.
  final VoidCallback? onReadingClub;
  final int year;
  final int currentYear;
  final List<int> availableYears;
  final bool isGoals;
  final bool showBookActions;
  final LibraryItemStatus? libraryStatus;
  final ValueChanged<int> onYearChanged;
  final VoidCallback onAdd;
  final VoidCallback onStatistics;
  final VoidCallback onYearSummary;
  final VoidCallback onQuotes;
  final bool showGameActions;
  final bool refreshingGames;
  final VoidCallback onRefreshGames;

  @override
  Widget build(BuildContext context) {
    return _PageHeader(
      title: 'Biblioteca',
      subtitle: '',
      compact: true,
      pinTrailingToEdge: true,
      trailing: Wrap(
        spacing: 12,
        runSpacing: 10,
        alignment: WrapAlignment.end,
        children: [
          if (showGameActions)
            IconButton(
              key: const ValueKey('library-refresh-games'),
              tooltip: refreshingGames
                  ? 'Actualizando logros…'
                  : 'Actualizar logros de esta vista',
              onPressed: refreshingGames ? null : onRefreshGames,
              icon: refreshingGames
                  ? const SizedBox.square(
                      dimension: 20,
                      child: CircularProgressIndicator(strokeWidth: 2))
                  : const Icon(Icons.sync_rounded),
            ),
          IconButton(
              key: const ValueKey('library-year-summary'),
              tooltip: 'Wrapped: tu año en Biblioteca',
              onPressed: onYearSummary,
              icon: const Icon(Icons.auto_awesome_rounded)),
          if (showBookActions) ...[
            if (onReadingClub != null)
              IconButton(
                  key: const ValueKey('library-reading-club'),
                  tooltip: 'Club de lectura',
                  onPressed: onReadingClub,
                  icon: const Icon(Icons.groups_outlined)),
            IconButton(
                tooltip: 'Citas de todos los libros',
                onPressed: onQuotes,
                icon: const Icon(Icons.format_quote_rounded)),
            IconButton(
                tooltip: 'Estadísticas de lectura',
                onPressed: onStatistics,
                icon: const Icon(Icons.insights_outlined)),
          ],
          if (isGoals || libraryStatus == LibraryItemStatus.completed)
            _LibraryGoalYearButton(
              year: year,
              currentYear: currentYear,
              availableYears: availableYears,
              onSelected: onYearChanged,
            ),
          _HeaderActionButton(
            label: isGoals ? 'Añadir propósito' : 'Añadir a Biblioteca',
            icon: Icons.add_rounded,
            onPressed: onAdd,
          ),
        ],
      ),
    );
  }
}

/// Años visibles uno al lado del otro (sin desplegable), de menor a mayor,
/// con el seleccionado resaltado.
class _LibraryGoalYearButton extends StatelessWidget {
  const _LibraryGoalYearButton({
    required this.year,
    required this.currentYear,
    required this.availableYears,
    required this.onSelected,
  });

  final int year;
  final int currentYear;
  final List<int> availableYears;
  final ValueChanged<int> onSelected;

  @override
  Widget build(BuildContext context) {
    final years = <int>{currentYear, year, ...availableYears}.toList()..sort();
    return Wrap(
      spacing: 8,
      runSpacing: 8,
      children: [
        for (final candidate in years)
          _FilterPill(
            key: ValueKey('library-year-$candidate'),
            label: candidate < currentYear
                ? 'Histórico · $candidate'
                : '$candidate',
            icon: Icons.calendar_today_outlined,
            selected: candidate == year,
            onTap: () => onSelected(candidate),
          ),
      ],
    );
  }
}

class _LibraryStatusTabs extends StatelessWidget {
  const _LibraryStatusTabs({required this.status, required this.onChanged});

  final LibraryItemStatus? status;
  final ValueChanged<LibraryItemStatus?> onChanged;

  @override
  Widget build(BuildContext context) {
    return Wrap(
      spacing: 8,
      runSpacing: 8,
      children: [
        for (final value in const [
          LibraryItemStatus.completed,
          LibraryItemStatus.inProgress,
          LibraryItemStatus.pending,
        ])
          _FilterPill(
            label: _libraryStatusPluralLabel(value),
            icon: _libraryStatusIcon(value),
            selected: status == value,
            onTap: () => onChanged(value),
          ),
        _FilterPill(
          label: 'Todo',
          icon: Icons.select_all_rounded,
          selected: status == null,
          onTap: () => onChanged(null),
        ),
      ],
    );
  }
}

class _LibraryTypeFilters extends StatelessWidget {
  const _LibraryTypeFilters({required this.selected, required this.onChanged});

  final LibraryItemType? selected;
  final ValueChanged<LibraryItemType?> onChanged;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        _FilterPill(
          label: 'Todas',
          icon: Icons.inventory_2_outlined,
          selected: selected == null,
          onTap: () => onChanged(null),
        ),
        for (final type in LibraryItemType.values) ...[
          const SizedBox(width: 10),
          _FilterPill(
            label: _libraryTypePluralLabel(type),
            icon: _libraryIcon(type),
            selected: selected == type,
            onTap: () => onChanged(type),
          ),
        ],
      ],
    );
  }
}

class _LibraryMainContent extends StatelessWidget {
  const _LibraryMainContent({
    required this.controller,
    required this.items,
    required this.selectedType,
    required this.onSelectedTypeChanged,
    required this.status,
    required this.overviewMode,
    required this.onOverviewModeChanged,
    required this.allSearchController,
    required this.allFilters,
    required this.allSortOrder,
    required this.onAllSearchChanged,
    required this.onAllSortChanged,
    required this.fillAvailableHeight,
    this.goalYear,
    this.filteredTypeKey,
  });

  final TodoWorkspace controller;
  final List<LibraryItem> items;
  final int? goalYear;
  final LibraryItemType? selectedType;
  final ValueChanged<LibraryItemType?> onSelectedTypeChanged;
  final LibraryItemStatus? status;
  final _LibraryOverviewMode overviewMode;
  final ValueChanged<_LibraryOverviewMode> onOverviewModeChanged;
  final TextEditingController allSearchController;
  final List<Widget> allFilters;
  final LibrarySortOrder allSortOrder;
  final VoidCallback onAllSearchChanged;
  final ValueChanged<LibrarySortOrder> onAllSortChanged;
  final bool fillAvailableHeight;
  final Key? filteredTypeKey;

  @override
  Widget build(BuildContext context) {
    // Los menús de los elementos añaden estas opciones tras las suyas.
    final addRequest = _libraryAddMenuRequest(
      controller: controller,
      selectedType: selectedType,
      status: status,
      goalYear: goalYear,
    );
    _libraryAddMenuContext = addRequest;
    final typeFilters = _LibraryTypeFilters(
      selected: selectedType,
      onChanged: onSelectedTypeChanged,
    );
    if (selectedType != null) {
      final selectedItems =
          items.where((item) => item.type == selectedType).toList();
      final single = _LibraryFilteredTypePanel(
        key: filteredTypeKey,
        controller: controller,
        type: selectedType!,
        items: selectedItems,
        status: status,
        isGoals: goalYear != null,
        typeFilters: typeFilters,
        sortOrder: allSortOrder,
        onSortChanged: onAllSortChanged,
      );
      final contextualSingle = GestureDetector(
        behavior: HitTestBehavior.translucent,
        onSecondaryTapUp: (details) => _showLibraryAddContextMenu(
          context: context,
          position: details.globalPosition,
          request: addRequest,
        ),
        child: single,
      );
      return fillAvailableHeight
          ? contextualSingle
          : SizedBox(height: 620, child: contextualSingle);
    }

    final overviewToolbar = _LibraryOverviewToolbar(
      filters: typeFilters,
      mode: overviewMode,
      onModeChanged: onOverviewModeChanged,
      totalCount: items.length,
      status: status,
      searchController: allSearchController,
      extraFilters: allFilters,
      sortOrder: allSortOrder,
      onSearchChanged: onAllSearchChanged,
      onSortChanged: onAllSortChanged,
    );
    final cards = Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        for (final type in LibraryItemType.values) ...[
          Expanded(
            child: _LibraryTypeCard(
              controller: controller,
              type: type,
              items: items.where((item) => item.type == type).toList(),
              allItems: items.where((item) => item.type == type).toList(),
              totalCount: items.where((item) => item.type == type).length,
              status: status,
              showStatus: false,
              isGoals: goalYear != null,
            ),
          ),
          if (type != LibraryItemType.values.last) const SizedBox(width: 14),
        ],
      ],
    );
    final overview = overviewMode == _LibraryOverviewMode.columns
        ? cards
        : _LibraryAllCoverGrid(
            items: items,
            controller: controller,
            isGoals: goalYear != null,
          );
    final contextualOverview = GestureDetector(
      behavior: HitTestBehavior.translucent,
      onSecondaryTapUp: (details) => _showLibraryAddContextMenu(
        context: context,
        position: details.globalPosition,
        request: addRequest,
      ),
      child: overview,
    );
    final content = fillAvailableHeight
        ? Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              overviewToolbar,
              const SizedBox(height: 12),
              Expanded(child: contextualOverview),
            ],
          )
        : Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              overviewToolbar,
              const SizedBox(height: 12),
              SizedBox(
                height:
                    overviewMode == _LibraryOverviewMode.columns ? 420 : 620,
                child: contextualOverview,
              ),
            ],
          );
    return content;
  }
}

class _LibraryOverviewToolbar extends StatelessWidget {
  const _LibraryOverviewToolbar({
    required this.filters,
    required this.mode,
    required this.onModeChanged,
    required this.totalCount,
    required this.status,
    required this.searchController,
    required this.extraFilters,
    required this.sortOrder,
    required this.onSearchChanged,
    required this.onSortChanged,
  });

  final Widget filters;
  final _LibraryOverviewMode mode;
  final ValueChanged<_LibraryOverviewMode> onModeChanged;
  final int totalCount;
  final LibraryItemStatus? status;
  final TextEditingController searchController;
  final List<Widget> extraFilters;
  final LibrarySortOrder sortOrder;
  final VoidCallback onSearchChanged;
  final ValueChanged<LibrarySortOrder> onSortChanged;

  @override
  Widget build(BuildContext context) {
    return _LibraryToolbarRow(
      chips: filters,
      controls: [
        ...extraFilters.map((f) => _LibraryToolbarControl(f, 150, 60)),
        _LibraryToolbarControl(
          SizedBox(
            width: 230,
            child: _CompactLibrarySearchField(
              controller: searchController,
              onChanged: onSearchChanged,
            ),
          ),
          230,
          64,
          elastico: true,
        ),
        _LibraryToolbarControl(
          _LibrarySortButton(
            label: _sortLabel(_effectiveSortOrderForAll(sortOrder)),
            onSelected: onSortChanged,
          ),
          130,
          70,
        ),
      ],
      trailing: _LibraryOverviewModeToggle(
        value: mode,
        onChanged: onModeChanged,
      ),
    );
  }
}

/// Control de la barra con su ancho ideal y el mínimo al que puede encogerse.
class _LibraryToolbarControl {
  const _LibraryToolbarControl(
    this.child,
    this.ideal,
    this.minimo, {
    this.elastico = false,
  });

  final Widget child;
  final double ideal;
  final double minimo;

  /// Los elásticos (la búsqueda) ceden ancho antes que los demás.
  final bool elastico;
}

List<double> _repartirAnchos(
  List<_LibraryToolbarControl> controles,
  double disponible,
) {
  var falta = controles.fold<double>(0, (s, c) => s + c.ideal) - disponible;
  final anchos = [for (final c in controles) c.ideal];
  for (final soloElasticos in [true, false]) {
    if (falta <= 0) break;
    final candidatos = [
      for (var i = 0; i < controles.length; i++)
        if (!soloElasticos || controles[i].elastico) i,
    ];
    final margen = candidatos.fold<double>(
      0,
      (s, i) => s + anchos[i] - controles[i].minimo,
    );
    if (margen <= 0) continue;
    final recorte = falta < margen ? falta : margen;
    for (final i in candidatos) {
      anchos[i] -= recorte * (anchos[i] - controles[i].minimo) / margen;
    }
    falta -= recorte;
  }
  return anchos;
}

/// Fila común de Biblioteca: los chips de tipo siempre en una sola línea a la
/// izquierda y los controles a la derecha, centrados con ellos. Si falta
/// espacio, los controles se encogen en lugar de partir los chips.
class _LibraryToolbarRow extends StatelessWidget {
  const _LibraryToolbarRow({
    required this.chips,
    required this.controls,
    this.trailing,
  });

  final Widget chips;
  final List<_LibraryToolbarControl> controls;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.center,
      children: [
        chips,
        const SizedBox(width: 16),
        Expanded(
          child: LayoutBuilder(
            builder: (context, constraints) {
              // Reparte el ancho: cada control conserva su tamaño ideal y,
              // si falta sitio, todos ceden a la vez hasta su mínimo.
              final fijo =
                  (trailing == null ? 0 : 86) + 10.0 * (controls.length - 1);
              final anchos = _repartirAnchos(
                controls,
                constraints.maxWidth - fijo,
              );
              return Row(
                mainAxisAlignment: MainAxisAlignment.end,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: [
                  for (var i = 0; i < controls.length; i++) ...[
                    if (i > 0) const SizedBox(width: 10),
                    ConstrainedBox(
                      constraints: BoxConstraints(maxWidth: anchos[i]),
                      child: controls[i].child,
                    ),
                  ],
                  if (trailing != null) ...[
                    const SizedBox(width: 10),
                    trailing!,
                  ],
                ],
              );
            },
          ),
        ),
      ],
    );
  }
}

class _LibraryOverviewModeToggle extends StatelessWidget {
  const _LibraryOverviewModeToggle({
    required this.value,
    required this.onChanged,
  });

  final _LibraryOverviewMode value;
  final ValueChanged<_LibraryOverviewMode> onChanged;

  @override
  Widget build(BuildContext context) {
    return Container(
      height: 38,
      padding: const EdgeInsets.all(2),
      decoration: BoxDecoration(
        color: context.visuals.panel,
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: const Color(0xFFE3D7C8)),
      ),
      child: SizedBox(
        width: 70,
        height: 34,
        child: Stack(
          children: [
            AnimatedAlign(
              alignment: value == _LibraryOverviewMode.columns
                  ? Alignment.centerLeft
                  : Alignment.centerRight,
              duration: const Duration(milliseconds: 220),
              curve: Curves.easeInOutCubic,
              child: Container(
                width: 35,
                height: 34,
                decoration: BoxDecoration(
                  color: const Color(0xFFE8F0E3),
                  borderRadius: BorderRadius.circular(999),
                ),
              ),
            ),
            Row(
              children: [
                _LibraryOverviewModeButton(
                  icon: Icons.view_column_rounded,
                  tooltip: 'Vista por columnas',
                  selected: value == _LibraryOverviewMode.columns,
                  onPressed: () => onChanged(_LibraryOverviewMode.columns),
                ),
                _LibraryOverviewModeButton(
                  icon: Icons.grid_view_rounded,
                  tooltip: 'Vista de portadas',
                  selected: value == _LibraryOverviewMode.covers,
                  onPressed: () => onChanged(_LibraryOverviewMode.covers),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

class _LibraryOverviewModeButton extends StatelessWidget {
  const _LibraryOverviewModeButton({
    required this.icon,
    required this.tooltip,
    required this.selected,
    required this.onPressed,
  });

  final IconData icon;
  final String tooltip;
  final bool selected;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    return Tooltip(
      message: tooltip,
      child: InkWell(
        onTap: onPressed,
        borderRadius: BorderRadius.circular(999),
        child: SizedBox(
          width: 35,
          height: 34,
          child: Center(
            child: AnimatedScale(
              duration: const Duration(milliseconds: 180),
              curve: Curves.easeOutCubic,
              scale: selected ? 1.06 : 1,
              child: Icon(
                icon,
                size: 19,
                color: selected
                    ? const Color(0xFF3F5B3B)
                    : context.visuals.textMuted,
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _LibraryAllCoverGrid extends StatelessWidget {
  const _LibraryAllCoverGrid({
    required this.items,
    required this.controller,
    required this.isGoals,
    this.status,
  });

  final List<LibraryItem> items;
  final TodoWorkspace controller;
  final bool isGoals;
  final LibraryItemStatus? status;

  @override
  Widget build(BuildContext context) {
    if (items.isEmpty) {
      return Center(
        child: Text(
          status == null
              ? 'No hay contenido para este filtro.'
              : _libraryEmptyStatusText(status),
          style: TextStyle(color: context.visuals.textMuted),
        ),
      );
    }
    return LayoutBuilder(
      builder: (context, constraints) {
        const margen = EdgeInsets.fromLTRB(6, 6, 6, 16);
        const separacionFilas = 24.0;
        const separacionColumnas = 20.0;
        const proporcion = 0.66;
        final maxExtent = constraints.maxWidth >= 980
            ? (isGoals ? 260.0 : 194.0)
            : constraints.maxWidth >= 720
                ? (isGoals ? 228.0 : 176.0)
                : (isGoals ? 200.0 : 154.0);
        double? altoPortada;
        if (isGoals) {
          final ancho = constraints.maxWidth - margen.horizontal;
          final columnas =
              max(1, (ancho / (maxExtent + separacionColumnas)).ceil());
          final filas = (items.length / columnas).ceil();
          final altoNormal = (ancho - (columnas - 1) * separacionColumnas) /
              columnas /
              proporcion;
          final altoDisponible = (constraints.maxHeight -
                  margen.vertical -
                  (filas - 1) * separacionFilas) /
              filas;
          if (altoDisponible < altoNormal &&
              altoDisponible >= altoNormal * 0.92) {
            altoPortada = altoDisponible.floorToDouble();
          }
        }
        return GridView.builder(
          padding: margen,
          gridDelegate: SliverGridDelegateWithMaxCrossAxisExtent(
            maxCrossAxisExtent: maxExtent,
            mainAxisSpacing: separacionFilas,
            crossAxisSpacing: separacionColumnas,
            childAspectRatio: proporcion,
            mainAxisExtent: altoPortada,
          ),
          itemCount: items.length,
          itemBuilder: (context, index) {
            final item = items[index];
            return _LibraryCoverGridCard(
              key: ValueKey(item.id),
              item: item,
              controller: controller,
              onTap: () => _showLibraryItemDetails(
                context,
                controller,
                items,
                item,
              ),
              onEdit: () => showDialog<void>(
                context: context,
                builder: (context) => _LibraryItemDialog(
                  controller: controller,
                  item: item,
                ),
              ),
              onDelete: () => _deleteLibraryEntry(context, controller, item,
                  isGoal: isGoals),
            );
          },
        );
      },
    );
  }
}

class _LibraryTypeCard extends StatelessWidget {
  const _LibraryTypeCard({
    required this.controller,
    required this.type,
    required this.items,
    required this.allItems,
    required this.totalCount,
    required this.status,
    required this.showStatus,
    required this.isGoals,
  });

  final TodoWorkspace controller;
  final LibraryItemType type;
  final List<LibraryItem> items;
  final List<LibraryItem> allItems;
  final int totalCount;
  final LibraryItemStatus? status;
  final bool showStatus;
  final bool isGoals;

  @override
  Widget build(BuildContext context) {
    return _SurfaceCard(
      padding: EdgeInsets.zero,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(18, 16, 18, 12),
            child: Row(
              children: [
                Container(
                  width: 42,
                  height: 42,
                  decoration: BoxDecoration(
                    color: _libraryColor(type).withValues(alpha: 0.14),
                    borderRadius: BorderRadius.circular(14),
                  ),
                  child: Icon(_libraryIcon(type), color: _libraryColor(type)),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Text(
                    _libraryTypePluralLabel(type),
                    style: const TextStyle(
                        fontSize: 18, fontWeight: FontWeight.w700),
                  ),
                ),
                _miniBadge(
                  '$totalCount ${_libraryStatusCountLabel(status, totalCount)}',
                  _libraryColor(type).withValues(alpha: 0.12),
                  _libraryColor(type),
                ),
              ],
            ),
          ),
          const Divider(height: 1),
          Expanded(
            child: items.isEmpty
                ? Padding(
                    padding: const EdgeInsets.all(18),
                    child: Align(
                      alignment: Alignment.topCenter,
                      child: Text(
                        _libraryEmptyStatusText(status),
                        textAlign: TextAlign.center,
                        style: TextStyle(color: context.visuals.textMuted),
                      ),
                    ),
                  )
                : ListView.separated(
                    padding: EdgeInsets.zero,
                    itemCount: items.length,
                    separatorBuilder: (context, index) =>
                        const Divider(height: 1),
                    itemBuilder: (context, index) {
                      final item = items[index];
                      return _LibraryItemRow(
                        item: item,
                        controller: controller,
                        showStatus: showStatus,
                        onTap: () => _showDetailDialog(context, item),
                        onEdit: () => _showEditDialog(context, item),
                        onDelete: () => _deleteLibraryEntry(
                            context, controller, item,
                            isGoal: isGoals),
                      );
                    },
                  ),
          ),
          InkWell(
            onTap: () => _showLibraryTypeList(context),
            child: Padding(
              padding: const EdgeInsets.fromLTRB(18, 14, 18, 16),
              child: Row(
                children: [
                  Expanded(
                    child: Text(
                      _librarySeeAllLabel(type, totalCount, status),
                      style: TextStyle(color: context.visuals.textMuted),
                    ),
                  ),
                  const Icon(Icons.chevron_right_rounded),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Future<void> _showDetailDialog(BuildContext context, LibraryItem item) =>
      _showLibraryItemDetails(context, controller, allItems, item);

  Future<void> _showEditDialog(BuildContext context, LibraryItem item) {
    return showDialog<void>(
      context: context,
      builder: (context) => _LibraryItemDialog(
        controller: controller,
        item: item,
      ),
    );
  }

  Future<void> _showLibraryTypeList(BuildContext context) async {
    await showDialog<void>(
      context: context,
      builder: (context) => _LibraryTypeListDialog(
        controller: controller,
        type: type,
        items: allItems,
        status: status,
        showStatus: showStatus,
        isGoals: isGoals,
      ),
    );
  }
}

class _LibraryFilteredTypePanel extends StatefulWidget {
  const _LibraryFilteredTypePanel({
    required this.controller,
    required this.type,
    required this.items,
    required this.status,
    required this.isGoals,
    required this.typeFilters,
    required this.sortOrder,
    required this.onSortChanged,
    super.key,
  });

  final LibrarySortOrder sortOrder;
  final ValueChanged<LibrarySortOrder> onSortChanged;
  final TodoWorkspace controller;
  final LibraryItemType type;
  final List<LibraryItem> items;
  final LibraryItemStatus? status;
  final bool isGoals;
  final Widget typeFilters;

  @override
  State<_LibraryFilteredTypePanel> createState() =>
      _LibraryFilteredTypePanelState();
}

class _LibraryFilteredTypePanelState extends State<_LibraryFilteredTypePanel> {
  late final TextEditingController _searchController;
  String? _universe;
  String? _saga;
  List<LibraryItem> get visibleItems =>
      _sortedItems(_filteredItems(widget.items));

  LibrarySortOrder get _sortOrder =>
      _effectiveSortOrderForType(widget.sortOrder, widget.type);

  @override
  void initState() {
    super.initState();
    _searchController = TextEditingController();
    widget.controller.steam.achievementsRevision.addListener(_loadAchievements);
    unawaited(_loadAchievements());
  }

  @override
  void didUpdateWidget(covariant _LibraryFilteredTypePanel oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.type != widget.type || oldWidget.items != widget.items) {
      unawaited(_loadAchievements());
    }
  }

  /// Lee del disco los logros guardados de los juegos, sin red, para poder
  /// filtrar y ordenar por ellos.
  Future<void> _loadAchievements() async {
    if (widget.type != LibraryItemType.game) return;
    await _refreshLibraryAchievementCache(widget.controller, widget.items);
    if (mounted) setState(() {});
  }

  @override
  void dispose() {
    widget.controller.steam.achievementsRevision
        .removeListener(_loadAchievements);
    _searchController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final filtered = _filteredItems(widget.items);
    final sorted = _sortedItems(filtered);
    final universeItems = widget.isGoals
        ? widget.items
        : widget.controller.libraryItems
            .where((item) => item.type == widget.type);
    final universes = _distinctNames(universeItems.map((i) => i.universeName));
    final sagas = _distinctNames(widget.items
        .where((i) => _universe == null || i.universeName == _universe)
        .map((i) => i.collectionName));
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        _LibraryToolbarRow(
          chips: widget.typeFilters,
          controls: [
            if (universes.isNotEmpty)
              _LibraryToolbarControl(
                _LibraryFilterButton(
                  tooltip: 'Filtrar por universo',
                  allLabel: 'Universos',
                  selected: _universe,
                  options: universes,
                  onSelected: (value) => setState(() {
                    _universe = value;
                    _saga = null;
                  }),
                ),
                150,
                60,
              ),
            if (sagas.isNotEmpty)
              _LibraryToolbarControl(
                _LibraryFilterButton(
                  tooltip: 'Filtrar por saga',
                  allLabel: 'Sagas',
                  selected: _saga,
                  options: sagas,
                  onSelected: (value) => setState(() => _saga = value),
                ),
                110,
                60,
              ),
            _LibraryToolbarControl(
              SizedBox(
                width: 230,
                child: _CompactLibrarySearchField(
                  controller: _searchController,
                  onChanged: () => setState(() {}),
                ),
              ),
              230,
              64,
              elastico: true,
            ),
            _LibraryToolbarControl(
              _LibrarySortButton(
                label: _sortLabelForType(_sortOrder, widget.type),
                type: widget.type,
                onSelected: widget.onSortChanged,
              ),
              130,
              70,
            ),
          ],
        ),
        const SizedBox(height: 12),
        Expanded(
          child: _LibraryAllCoverGrid(
            items: sorted,
            controller: widget.controller,
            status: widget.status,
            isGoals: widget.isGoals,
          ),
        ),
      ],
    );
  }

  List<LibraryItem> _filteredItems(List<LibraryItem> source) {
    final query = _searchController.text.trim().paraBuscar;
    return source
        .where((item) => _universe == null || item.universeName == _universe)
        .where((item) => _saga == null || item.collectionName == _saga)
        .where((item) =>
            _sortOrder != LibrarySortOrder.achievementsComplete ||
            _libraryHasAllAchievements(item))
        .where((item) =>
            query.isEmpty || _searchableText(item).paraBuscar.contains(query))
        .toList();
  }

  List<String> _distinctNames(Iterable<String?> values) =>
      _libraryDistinctNames(values);

  List<LibraryItem> _sortedItems(List<LibraryItem> source) {
    return _sortLibraryItems(source, _sortOrder);
  }
}

class _CompactLibrarySearchField extends StatelessWidget {
  const _CompactLibrarySearchField({
    required this.controller,
    required this.onChanged,
  });

  final TextEditingController controller;
  final VoidCallback onChanged;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      height: 38,
      child: TextField(
        controller: controller,
        onChanged: (_) => onChanged(),
        decoration: InputDecoration(
          isDense: true,
          contentPadding: const EdgeInsets.symmetric(vertical: 8),
          prefixIcon: const Icon(Icons.search_rounded, size: 20),
          prefixIconConstraints:
              const BoxConstraints(minWidth: 38, minHeight: 38),
          suffixIconConstraints:
              const BoxConstraints(minWidth: 38, minHeight: 38),
          suffixIcon: controller.text.trim().isEmpty
              ? null
              : IconButton(
                  padding: EdgeInsets.zero,
                  constraints:
                      const BoxConstraints.tightFor(width: 38, height: 38),
                  icon: const Icon(Icons.close_rounded, size: 18),
                  tooltip: 'Limpiar búsqueda',
                  onPressed: () {
                    controller.clear();
                    onChanged();
                  },
                ),
        ),
      ),
    );
  }
}

class _LibrarySortButton extends StatelessWidget {
  const _LibrarySortButton({
    required this.label,
    this.type,
    required this.onSelected,
  });

  final String label;
  final LibraryItemType? type;
  final ValueChanged<LibrarySortOrder> onSelected;

  @override
  Widget build(BuildContext context) {
    return PopupMenuButton<LibrarySortOrder>(
      tooltip: 'Ordenar',
      position: PopupMenuPosition.under,
      offset: const Offset(0, 8),
      onSelected: onSelected,
      itemBuilder: (context) => [
        for (final order
            in type == null ? _sortOptionsForAll() : _sortOptionsForType(type!))
          PopupMenuItem(
            value: order,
            child: Text(
              type == null
                  ? _sortLabel(order)
                  : _sortLabelForType(order, type!),
            ),
          ),
      ],
      child: IgnorePointer(
        child: Container(
          height: 38,
          padding: const EdgeInsets.symmetric(horizontal: 14),
          decoration: BoxDecoration(
            color: context.visuals.panel,
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: const Color(0xFFE8DCCB)),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Flexible(
                child: Text(
                  label,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: context.visuals.textStrong,
                    fontSize: 14,
                    fontWeight: FontWeight.w700,
                  ),
                ),
              ),
              const SizedBox(width: 8),
              Icon(
                Icons.expand_more_rounded,
                size: 18,
                color: context.visuals.textStrong,
              ),
            ],
          ),
        ),
      ),
    );
  }
}

List<String> _libraryDistinctNames(Iterable<String?> values) {
  final names = values
      .map((value) => value?.trim() ?? '')
      .where((value) => value.isNotEmpty)
      .toSet()
      .toList();
  names.sort((a, b) => a.toLowerCase().compareTo(b.toLowerCase()));
  return names;
}

class _LibraryFilterButton extends StatelessWidget {
  const _LibraryFilterButton({
    required this.tooltip,
    required this.allLabel,
    required this.selected,
    required this.options,
    required this.onSelected,
  });

  final String tooltip;
  final String allLabel;
  final String? selected;
  final List<String> options;
  final ValueChanged<String?> onSelected;

  @override
  Widget build(BuildContext context) {
    return PopupMenuButton<String>(
      tooltip: tooltip,
      position: PopupMenuPosition.under,
      offset: const Offset(0, 8),
      onSelected: (value) => onSelected(value.isEmpty ? null : value),
      itemBuilder: (context) => [
        PopupMenuItem(value: '', child: Text(allLabel)),
        for (final option in options)
          PopupMenuItem(value: option, child: Text(option)),
      ],
      child: IgnorePointer(
        child: Container(
          height: 38,
          constraints: const BoxConstraints(maxWidth: 220),
          padding: const EdgeInsets.symmetric(horizontal: 14),
          decoration: BoxDecoration(
            color: context.visuals.panel,
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: const Color(0xFFE8DCCB)),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Flexible(
                child: Text(
                  selected ?? allLabel,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: context.visuals.textStrong,
                    fontSize: 14,
                    fontWeight: FontWeight.w700,
                  ),
                ),
              ),
              const SizedBox(width: 8),
              Icon(
                Icons.expand_more_rounded,
                size: 18,
                color: context.visuals.textStrong,
              ),
            ],
          ),
        ),
      ),
    );
  }
}
